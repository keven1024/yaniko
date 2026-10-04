use std::{convert::Infallible, time::Duration};

use crate::config::get_config;
use crate::handler;
use crate::middleware::IPInfo;
use crate::utils::{self, HttpCommand};
use async_stream::stream;
use axum::Extension;
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::HeaderMap;
use axum::http::header::{CONTENT_ENCODING, CONTENT_LENGTH};
use axum::http::request::Parts;
use axum::{
    http::StatusCode,
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};
use rand::prelude::IndexedRandom;
use serde_json::json;
use tokio::time::{Instant, sleep};

pub async fn handle_http(
    // Extension(_user_info): Extension<UserInfo>,
    Extension(ip_info): Extension<IPInfo>,
    req: Request,
) -> impl IntoResponse {
    let started_at = Instant::now();
    let command: utils::HttpCommand = utils::parse_http_command(req.uri().path()).unwrap();

    if !command.delay.is_empty() {
        let delay = calc_delay(&command, 0);
        sleep(Duration::from_secs_f64(delay)).await;
    }

    let status = StatusCode::from_u16(command.status).unwrap_or(StatusCode::OK);
    let mut response_headers = HeaderMap::try_from(&command.headers).expect("parse header error");
    let data: serde_json::Value;
    if !command.body.is_empty() {
        if command.stream.is_none() {
            return (
                status,
                response_headers,
                Body::from(render_body(&command).expect("encoding body error")),
            )
                .into_response();
        }
    }

    let (parts, body) = req.into_parts();
    let Parts {
        method,
        uri,
        headers,
        ..
    } = parts;

    let cfg = get_config();

    let response_body = handler::parse_body(&headers, body)
        .await
        .expect("parse body error");
    data = json!({
        "method": method.to_string(),
        "url": format!(
            "{}{}",
            cfg.url.trim_end_matches('/').to_string(),
            uri.path_and_query()
                .map(|value| value.as_str())
                .unwrap_or("")
        ),
        "path": uri.path().to_string(),
        "params": handler::parse_params(uri.query().unwrap_or_default()),
        "headers": handler::parse_headers(&headers),
        "body": response_body,
        "ip": utils::get_ip_info(&ip_info.ip).unwrap_or(serde_json::Value::Null),
        "duration_ms": started_at.elapsed().as_millis()
    });

    if command.stream.is_some() {
        response_headers.remove(CONTENT_LENGTH);
        let body: Vec<serde_json::Value> = if !command.body.is_empty() {
            command.body.iter().map(|v| json!(v)).collect()
        } else {
            data.as_object()
                .map(|object| {
                    object
                        .iter()
                        .map(|(k, v)| json!({ (k.to_owned()): v }))
                        .collect()
                })
                .unwrap_or_default()
        };
        match command.stream.as_deref() {
            Some("sse") => {
                response_headers.remove(CONTENT_ENCODING);
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                             let delay = calc_delay(&command,index);
                             sleep(Duration::from_secs_f64(delay)).await;
                        }
                        match chunk{
                           serde_json::Value::Object(obj) =>{
                                yield Event::default().json_data(obj);
                           }
                            _=>{
                                yield Ok::<Event, axum::Error>(Event::default().data(chunk.to_string()));
                            }
                        }
                    }
                };
                return (
                    status,
                    response_headers,
                    Sse::new(body_stream).keep_alive(
                        KeepAlive::new()
                            .interval(Duration::from_secs(15))
                            .text("keep-alive"),
                    ),
                )
                    .into_response();
            }
            Some("stream") => {
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                             let delay = calc_delay(&command,index);
                             sleep(Duration::from_secs_f64(delay)).await;
                        }
                        yield Ok::<Bytes, Infallible>(Bytes::from(utils::get_compress_json(&command.encoding, chunk).expect("encoding body error")));
                    }
                };
                return (status, response_headers, Body::from_stream(body_stream)).into_response();
            }
            _ => {}
        }
    }
    return (
        status,
        response_headers,
        Body::from(
            utils::get_compress_json(
                &command.encoding,
                json!({
                    "success":true,"data":data
                }),
            )
            .expect("encoding body error"),
        ),
    )
        .into_response();
}

fn calc_delay(command: &utils::HttpCommand, index: usize) -> f64 {
    let mut rng = rand::rng();
    if command.body.len() != command.delay.len() {
        command.delay.choose(&mut rng).copied().unwrap_or_default()
    } else {
        command.delay.get(index).copied().unwrap_or_default()
    }
}

fn render_body(command: &HttpCommand) -> Result<Vec<u8>, String> {
    let body_str = {
        let mut rng = rand::rng();
        command.body.choose(&mut rng).cloned().unwrap_or_default()
    };
    let body_json = serde_json::from_str::<serde_json::Value>(&body_str);
    if body_json.is_ok() {
        utils::get_compress_json(
            &command.encoding,
            json!({
                "success":true,"data":body_json.unwrap()
            }),
        )
    } else {
        utils::get_compress_str(&command.encoding, &body_str)
    }
}
