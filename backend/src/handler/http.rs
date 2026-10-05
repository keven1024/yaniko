use std::{convert::Infallible, time::Duration};

use crate::handler;
use crate::middleware::IPInfo;
use crate::utils::{self, HttpCommand};
use async_stream::stream;
use axum::Extension;
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::HeaderMap;
use axum::http::header::{CONTENT_ENCODING, CONTENT_LENGTH};
use axum::{
    http::StatusCode,
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};
use json_patch::merge;
use rand::prelude::IndexedRandom;
use serde_json::json;
use std::error::Error;
use tokio::time::{Instant, sleep};

pub async fn handle_http(
    // Extension(_user_info): Extension<UserInfo>,
    Extension(ip_info): Extension<IPInfo>,
    req: Request,
) -> impl IntoResponse {
    let started_at = Instant::now();
    let command: utils::HttpCommand = utils::parse_http_command(req.uri().path()).unwrap();

    if !command.delay.is_empty() {
        let delay = handler::calc_delay(&command.body, &command.delay, 0);
        sleep(Duration::from_secs_f64(delay)).await;
    }

    let status = StatusCode::from_u16(command.status).unwrap_or(StatusCode::OK);
    let mut response_headers = HeaderMap::try_from(&command.headers).expect("parse header error");
    let mut data: serde_json::Value;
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
    let response_body = handler::parse_body(&parts.headers, body)
        .await
        .expect("parse body error");
    data = handler::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
    merge(
        &mut data,
        &json!({
            "body":response_body
        }),
    );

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
                             let delay = handler::calc_delay(&command.body,&command.delay,index);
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
                             let delay = handler::calc_delay(&command.body,&command.delay,index);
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

fn render_body(command: &HttpCommand) -> Result<Vec<u8>, Box<dyn Error>> {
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
