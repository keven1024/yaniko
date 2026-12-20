use crate::domain::request_interaction::{Direction, Model as Interaction};
use crate::domain::request_log::{Model as RequestLog, Outcome};
use crate::handler::response;
use crate::middleware::{IPInfo, cookie::UserInfo};
use crate::repo::{request_interaction, request_log};
use crate::schema::request_log::Column;
use crate::service::{self, BodyStream};
use crate::utils;
use async_stream::try_stream;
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
use futures_lite::StreamExt;
use json_patch::merge;
use percent_encoding::percent_decode_str;
use sea_orm::{ColumnTrait, Condition};
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::time::Instant;
use uuid::Uuid;

pub(super) struct RequestGuard {
    id: OnceLock<Uuid>,
    started_at: Instant,
}

impl RequestGuard {
    pub(super) fn new(started_at: Instant) -> Arc<Self> {
        Arc::new(Self {
            id: OnceLock::new(),
            started_at,
        })
    }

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
    let mut command = service::parse_http_command(path.as_ref())
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let (parts, body) = req.into_parts();
    let request_body_info = service::parse_body(&parts.headers, body)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let mut data = service::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
    merge(
        &mut data,
        &json!({
            "body":request_body_info
        }),
    );

    let mut body: BodyStream<Value> = Box::pin(futures_lite::stream::empty());
    if command.script.is_empty() {
        body = command.build_body_stream(&data);
    } else {
        service::execute_script_http_command(&mut command, &mut body, &data)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    }

    let status = StatusCode::from_u16(command.status)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let mut response_headers = HeaderMap::try_from(&command.headers)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    if command.stream.as_deref() == Some("sse") {
        response_headers.remove(CONTENT_TYPE);
        response_headers.remove(CONTENT_ENCODING);
    } else {
        response_headers
            .entry(CONTENT_TYPE)
            .or_insert(HeaderValue::from_static("application/json; charset=utf-8"));
    }

    if command.stream.is_some() {
        response_headers.remove(CONTENT_LENGTH);
    }
    // 主日志写入成功后启用守卫，流式响应持有它直到流结束或被取消。
    let guard = Arc::new(RequestGuard {
        id: OnceLock::new(),
        started_at,
    });
    let (mut response, response_body) = match output.stream.as_deref() {
        Some(kind @ ("sse" | "stream")) => {
            let guard = guard.clone();
            let response = if kind == "sse" {
                response_headers.remove(CONTENT_ENCODING);
                let body_stream = encode_chunks(output.body, guard, |chunk| match chunk {
                    Value::Object(obj) => Event::default().json_data(obj),
                    _ => Ok(Event::default().data(chunk.to_string())),
                });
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
                let body_stream = encode_chunks(output.body, guard, move |chunk| {
                    utils::get_compress_json(&output.encoding, chunk)
                        .map(Bytes::from)
                        .map_err(|error| axum::Error::new(error.to_string()))
                });
                (status, response_headers, Body::from_stream(body_stream)).into_response()
            };
            (response, json!({"type": kind, "content": []}))
        }
        _ => {
            let (body, response_body) = render_response_body(
                output
                    .body
                    .next()
                    .await
                    .transpose()
                    .expect("read body error")
                    .as_ref()
                    .and_then(Value::as_str),
                data,
                &output.encoding,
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
        } else if output.stream.as_deref() == Some("sse") {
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
    if !matches!(output.stream.as_deref(), Some("sse" | "stream"))
        || parts.method == axum::http::Method::HEAD
        || matches!(status, StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED)
    {
        guard.finish(Outcome::Completed).await;
    }
    response
}

fn encode_chunks<T>(
    body: service::BodyStream,
    guard: Arc<RequestGuard>,
    encode: impl Fn(&Value) -> Result<T, axum::Error>,
) -> impl futures_core::Stream<Item = Result<T, axum::Error>> {
    try_stream! {
        let mut body = body.enumerate();
        while let Some((index, chunk)) = body.next().await {
            let chunk = chunk.map_err(axum::Error::new)?;
            let encoded = encode(&chunk)?;
            log_response_chunk(guard.id.get().copied(), index, chunk).await;
            yield encoded;
        }
        guard.finish(Outcome::Completed).await;
    }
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
