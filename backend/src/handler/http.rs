use crate::domain::request_log::{Model as RequestLog, Protocol};
use crate::middleware::{IPInfo, cookie::UserInfo};
use crate::repo::request_log;
use crate::service;
use crate::utils;
use async_stream::stream;
use axum::Extension;
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue};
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
use serde_json::{Value, json};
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

    if command.stream.is_some() {
        response_headers.remove(CONTENT_LENGTH);
    }
    let (response, response_body) = match command.stream.as_deref() {
        Some(kind @ ("sse" | "stream")) => {
            let body = service::get_body_chunks(&command.body, &data);
            let response_body = json!({"type": kind, "content": body});
            let response = if kind == "sse" {
                response_headers.remove(CONTENT_ENCODING);
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                            sleep(Duration::from_secs_f64(service::calc_delay(&command.body, &command.delay, index))).await;
                        }
                        match chunk {
                            Value::Object(obj) => {
                                yield Event::default().json_data(obj);
                           }
                            _ => {
                                yield Ok::<Event, axum::Error>(Event::default().data(chunk.to_string()));
                            }
                        }
                    }
                };
                (
                    status,
                    response_headers,
                    Sse::new(body_stream).keep_alive(
                        KeepAlive::new()
                            .interval(Duration::from_secs(15))
                            .text("keep-alive"),
                    ),
                )
                    .into_response()
            } else {
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                            sleep(Duration::from_secs_f64(service::calc_delay(&command.body, &command.delay, index))).await;
                        }
                        yield Ok::<Bytes, Infallible>(Bytes::from(utils::get_compress_json(&command.encoding, chunk).expect("encoding body error")));
                    }
                };
                (status, response_headers, Body::from_stream(body_stream)).into_response()
            };
            (response, response_body)
        }
        _ => {
            let (body, response_body) = render_response_body(
                command
                    .body
                    .choose(&mut rand::rng())
                    .filter(|_| command.stream.is_none())
                    .map(String::as_str),
                data,
                &command.encoding,
            )
            .expect("encoding body error");
            (
                (status, response_headers, Body::from(body)).into_response(),
                response_body,
            )
        }
    };

    if let Err(error) = request_log::create(RequestLog {
        session_id: user_info.session_id.clone(),
        method: parts.method.to_string(),
        protocol: if request_body_info["type"] == "grpc" {
            Protocol::Grpc
        } else if command.stream.as_deref() == Some("sse") {
            Protocol::Sse
        } else {
            Protocol::Http
        },
        status: status.as_u16(),
        path: parts.uri.path().to_owned(),
        ip: ip_info.ip.clone(),
        payload: json!({
            "request": {
                "header": service::parse_headers(&parts.headers),
                "body": request_body_info,
            },
            "respond": {
                "header": service::parse_headers(response.headers()),
                "body": response_body,
            },
        }),
        ..Default::default()
    })
    .await
    {
        tracing::warn!(%error, "failed to save request log");
    }
    response
}

fn render_response_body(
    raw: Option<&str>,
    data: Value,
    encoding: &str,
) -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    let content = match raw {
        Some(raw) => match serde_json::from_str::<Value>(raw) {
            Ok(value) => value,
            Err(_) => {
                return Ok((
                    utils::get_compress_str(encoding, raw)?,
                    json!({"type": "text", "content": raw}),
                ));
            }
        },
        None => json!({"success": true, "data": data}),
    };
    return Ok((
        utils::get_compress_byte(encoding, serde_json::to_vec(&content)?)?,
        json!({"type": "json", "content": content}),
    ));
}

// #[test]
// fn logged_body_matches_uncompressed_response() {
//     for (raw, kind, content) in [
//         (Some("hello"), "text", json!("hello")),
//         (Some(r#""hello""#), "json", json!("hello")),
//         (Some(r#"{"ok": true}"#), "json", json!({"ok": true})),
//         (None, "json", json!({"success": true, "data": {"id": 1}})),
//     ] {
//         let (bytes, logged) = render_response_body(raw, json!({"id": 1}), "").unwrap();
//         assert_eq!(logged, json!({"type": kind, "content": content}));
//         if kind == "text" {
//             assert_eq!(bytes, b"hello");
//         } else {
//             assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), content);
//         }
//     }
// }
