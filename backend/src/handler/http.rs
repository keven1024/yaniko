use crate::domain::request_interaction::{Direction, Model as Interaction};
use crate::domain::request_log::{Model as RequestLog, Outcome, Protocol};
use crate::handler::response;
use crate::middleware::{IPInfo, cookie::UserInfo};
use crate::repo::{request_interaction, request_log};
use crate::schema::request_log::Column;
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
use sea_orm::{ColumnTrait, Condition};
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::time::{Instant, sleep};
use uuid::Uuid;

struct RequestGuard {
    id: OnceLock<Uuid>,
    started_at: Instant,
}

impl RequestGuard {
    fn finish(&self, outcome: Outcome) -> impl Future<Output = ()> + 'static {
        let id = self.id.get().copied();
        let duration = self.started_at.elapsed().as_secs_f64() * 1000.0;
        async move {
            let Some(id) = id else { return };
            let log = RequestLog {
                outcome: Some(outcome),
                duration: Some(duration),
                ..Default::default()
            };
            let condition = Condition::all()
                .add(Column::Id.eq(id))
                .add(Column::Outcome.is_null());
            if let Err(error) = request_log::update(log, condition).await {
                tracing::warn!(%error, %id, "failed to update request log");
            }
        }
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(self.finish(Outcome::Failed));
        }
    }
}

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

    let delay = service::calc_delay(&command.body, &command.delay, 0);
    let status = StatusCode::from_u16(command.status).unwrap_or(StatusCode::OK);
    let mut response_headers: HeaderMap =
        HeaderMap::try_from(&command.headers).expect("parse header error");
    response_headers
        .entry(CONTENT_TYPE)
        .or_insert(HeaderValue::from_static("application/json; charset=utf-8"));

    if command.stream.is_some() {
        response_headers.remove(CONTENT_LENGTH);
    }
    // 主日志写入成功后启用守卫，流式响应持有它直到流结束或被取消。
    let guard = Arc::new(RequestGuard {
        id: OnceLock::new(),
        started_at,
    });
    let (mut response, response_body) = match command.stream.as_deref() {
        Some(kind @ ("sse" | "stream")) => {
            let guard = guard.clone();
            let body = service::get_body_chunks(&command.body, &data);
            let response_body = json!({"type": kind, "content": body});
            let response = if kind == "sse" {
                response_headers.remove(CONTENT_ENCODING);
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                            sleep(Duration::from_secs_f64(service::calc_delay(&command.body, &command.delay, index))).await;
                        }
                        let event = match &chunk {
                            Value::Object(obj) => Event::default().json_data(obj),
                            _ => Ok::<Event, axum::Error>(Event::default().data(chunk.to_string())),
                        };
                        if event.is_err() {
                            yield event;
                            return;
                        }
                        log_response_chunk(guard.id.get().copied(), index, chunk).await;
                        yield event;
                    }
                    guard.finish(Outcome::Completed).await;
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
                        let bytes = utils::get_compress_json(&command.encoding, &chunk)
                            .map(Bytes::from)
                            .map_err(|error| std::io::Error::other(error.to_string()));
                        if bytes.is_err() {
                            yield bytes;
                            return;
                        }
                        log_response_chunk(guard.id.get().copied(), index, chunk).await;
                        yield bytes;
                    }
                    guard.finish(Outcome::Completed).await;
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

    match request_log::create(RequestLog {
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
        Ok(log) => {
            response.headers_mut().insert(
                "yaniko-request-id",
                HeaderValue::from_str(&log.id.to_string()).expect("UUID is a valid header value"),
            );
            let _ = guard.id.set(log.id);
        }
        Err(error) => tracing::warn!(%error, "failed to save request log"),
    }
    if delay > 0.0 {
        sleep(Duration::from_secs_f64(delay)).await;
    }
    if !matches!(command.stream.as_deref(), Some("sse" | "stream"))
        || parts.method == axum::http::Method::HEAD
        || matches!(status, StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED)
    {
        guard.finish(Outcome::Completed).await;
    }
    response
}

async fn log_response_chunk(id: Option<Uuid>, index: usize, chunk: Value) {
    let Some(id) = id else {
        return;
    };
    if let Err(error) = request_interaction::create(Interaction {
        request_log_id: id,
        direction: Direction::Outbound,
        payload: json!({"index": index, "content": chunk}),
        ..Default::default()
    })
    .await
    {
        tracing::warn!(%error, request_log_id = %id, index, "failed to save request interaction");
    }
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
        None => response::wrap(true, None, data),
    };
    return Ok((
        utils::get_compress_json(encoding, &content)?,
        json!({"type": "json", "content": content}),
    ));
}
