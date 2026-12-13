use crate::domain::request_log::{Model as RequestLog, Protocol};
use crate::middleware::{IPInfo, cookie::UserInfo};
use crate::repo::request_log;
use crate::service::{self};
use crate::utils;
use async_stream::stream;
use axum::Extension;
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::HeaderValue;
use axum::http::header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, request::Parts};
use axum::{
    http::StatusCode,
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};
use json_patch::merge;
use percent_encoding::percent_decode_str;
use rand::prelude::IndexedRandom;
use serde_json::json;
use std::error::Error;
use std::{convert::Infallible, time::Duration};
use tokio::time::{Instant, sleep};

pub async fn handle_http(
    Extension(user_info): Extension<UserInfo>,
    Extension(ip_info): Extension<IPInfo>,
    req: Request,
) -> impl IntoResponse {
    let started_at = Instant::now();
    let path = percent_decode_str(req.uri().path()).decode_utf8_lossy();
    let mut command = service::parse_http_command(path.as_ref()).await.unwrap();

    let (parts, body) = req.into_parts();
    let request_body_info = service::parse_body(&parts.headers, body)
        .await
        .expect("parse body error");
    let mut data = service::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
    merge(
        &mut data,
        &json!({
            "body":request_body_info
        }),
    );

    // 执行脚本
    if !command.script.is_empty() {
        command = service::execute_script_http_command(command, data.clone())
            .await
            .unwrap();
    }

    if !command.delay.is_empty() {
        let delay = service::calc_delay(&command.body, &command.delay, 0);
        sleep(Duration::from_secs_f64(delay)).await;
    }
    let status = StatusCode::from_u16(command.status).unwrap_or(StatusCode::OK);
    let mut response_headers: HeaderMap =
        HeaderMap::try_from(&command.headers).expect("parse header error");
    response_headers
        .entry(CONTENT_TYPE)
        .or_insert(HeaderValue::from_static("application/json; charset=utf-8"));

    if command.stream.is_none() && !command.body.is_empty() {
        let body_str = get_random_body_str(&command.body);
        let body = render_body(&body_str, &command.encoding).expect("encoding body error");
        save_request_log(
            &user_info,
            &ip_info,
            &parts,
            status,
            request_body_info,
            None,
        )
        .await;

        return (status, response_headers, Body::from(body)).into_response();
    }

    // 流式处理
    if command.stream.is_some() {
        response_headers.remove(CONTENT_LENGTH);
        let body: Vec<serde_json::Value> = service::get_body_chunks(&command.body, &data);
        match command.stream.as_deref() {
            Some("sse") => {
                response_headers.remove(CONTENT_ENCODING);
                save_request_log(
                    &user_info,
                    &ip_info,
                    &parts,
                    status,
                    request_body_info,
                    Some(Protocol::Sse),
                )
                .await;
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                             let delay = service::calc_delay(&command.body,&command.delay,index);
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
                save_request_log(
                    &user_info,
                    &ip_info,
                    &parts,
                    status,
                    request_body_info,
                    None,
                )
                .await;
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                             let delay = service::calc_delay(&command.body,&command.delay,index);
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

    let response_payload = json!({
        "success": true,
        "data": data,
    });
    let body_str = serde_json::to_string(&response_payload).expect("serialize response body error");
    let body = render_body(&body_str, &command.encoding).expect("encoding body error");
    save_request_log(
        &user_info,
        &ip_info,
        &parts,
        status,
        request_body_info,
        None,
    )
    .await;

    (status, response_headers, Body::from(body)).into_response()
}

async fn save_request_log(
    user_info: &UserInfo,
    ip_info: &IPInfo,
    parts: &Parts,
    status: StatusCode,
    body_info: serde_json::Value,
    protocol: Option<Protocol>,
) {
    if let Err(error) = request_log::create(RequestLog {
        session_id: user_info.session_id.clone(),
        method: parts.method.to_string(),
        protocol: if body_info["type"] == "grpc" {
            Protocol::Grpc
        } else {
            protocol.unwrap_or_default()
        },
        status: status.as_u16(),
        path: parts.uri.path().to_owned(),
        ip: ip_info.ip.clone(),
        payload: json!({
            "header": service::parse_headers(&parts.headers),
            "body": body_info,
        }),
        ..Default::default()
    })
    .await
    {
        tracing::warn!(%error, "failed to save request log");
    }
}

fn get_random_body_str(body: &[String]) -> String {
    let mut rng = rand::rng();
    body.choose(&mut rng).cloned().unwrap_or_default()
}

fn render_body(body_str: &str, encoding: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    if let Ok(body_json) = serde_json::from_str::<serde_json::Value>(body_str) {
        utils::get_compress_json(encoding, body_json)
    } else {
        utils::get_compress_str(encoding, body_str)
    }
}
