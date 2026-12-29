use crate::domain::request_log::{Model as RequestLog, Outcome};
use crate::handler::response;
use crate::middleware::{IPInfo, cookie::UserInfo};
use crate::service::{self, LogEvent};
use crate::utils;
use axum::{
    Extension,
    body::{Body, Bytes},
    extract::Request,
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE},
    },
    response::{IntoResponse, Response},
};
use futures_lite::StreamExt;
use json_patch::merge;
use percent_encoding::percent_decode_str;
use serde_json::{Value, json};
use std::io::{Error, ErrorKind};
use tokio::time::{Instant, sleep_until};

pub async fn handle_http(
    Extension(user_info): Extension<UserInfo>,
    Extension(ip_info): Extension<IPInfo>,
    req: Request,
) -> Result<Response, Response> {
    let started_at = Instant::now();
    // 主日志入队成功后启用守卫，流式响应持有它直到流结束或被取消。
    let guard = service::RequestGuard::new(started_at, service::get_log_queue());
    guard
        .upsert_log_event(LogEvent::Create(RequestLog {
            session_id: user_info.session_id,
            ip: ip_info.ip.clone(),
            method: req.method().to_string(),
            path: req.uri().path().to_owned(),
            payload: Some(service::build_http_payload(
                req.headers(),
                Value::Null,
                &HeaderMap::new(),
                Value::Null,
            )),
            ..Default::default()
        }))
        .await;
    let path = percent_decode_str(req.uri().path()).decode_utf8_lossy();
    let mut command = service::parse_http_command(path.as_ref())
        .await
        .map_err(|e| response::error(StatusCode::BAD_REQUEST, e))?;

    guard
        .upsert_log_event(LogEvent::Update(RequestLog {
            status: command.status,
            protocol: service::parse_protocol(&command, &Value::Null),
            ..Default::default()
        }))
        .await;
    let (mut parts, body) = req.into_parts();
    let request_body_info = service::parse_body(&parts.headers, body)
        .await
        .map_err(|e| response::error(StatusCode::BAD_REQUEST, e))?;
    if guard.id().is_some() && !request_body_info.is_null() {
        guard
            .upsert_log_event(LogEvent::Update(RequestLog {
                status: command.status,
                protocol: service::parse_protocol(&command, &request_body_info),
                payload: Some(service::build_http_payload(
                    &parts.headers,
                    request_body_info.clone(),
                    &HeaderMap::new(),
                    Value::Null,
                )),
                ..Default::default()
            }))
            .await;
    }
    let mut data = service::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
    merge(
        &mut data,
        &json!({
            "body":request_body_info
        }),
    );

    let mut body = if command.script.is_empty() {
        command.build_body_stream(&data)
    } else {
        command
            .execute_script(&data)
            .await
            .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?
    };

    let status = StatusCode::from_u16(command.status)
        .map_err(|e| response::error(StatusCode::BAD_REQUEST, e))?;
    let mut response_headers = HeaderMap::try_from(&command.headers)
        .map_err(|e| response::error(StatusCode::BAD_REQUEST, e))?;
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
    let deadline = command.abort.map(|abort| started_at + abort);
    let protocol = service::parse_protocol(&command, &request_body_info);
    if !command.script.is_empty() {
        guard
            .upsert_log_event(LogEvent::Update(RequestLog {
                status: status.as_u16(),
                protocol: protocol.clone(),
                ..Default::default()
            }))
            .await;
    }
    let (mut response, response_body) = match command.stream.as_deref() {
        Some(kind @ ("sse" | "stream" | "ws")) => {
            let response = match kind {
                "ws" => {
                    match service::ws_response(&mut parts, body, data, guard.clone(), deadline)
                        .await
                    {
                        Ok(response) => response,
                        Err(response) => {
                            guard
                                .upsert_log_event(LogEvent::Update(RequestLog {
                                    status: response.status().as_u16(),
                                    protocol,
                                    ..Default::default()
                                }))
                                .await;
                            return Err(response);
                        }
                    }
                }
                "sse" => (
                    status,
                    response_headers,
                    service::sse_response(body, guard.clone(), deadline, command.keep_alive),
                )
                    .into_response(),
                _ => (
                    status,
                    response_headers,
                    service::stream_response(body, guard.clone(), &command.encoding, deadline)
                        .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?,
                )
                    .into_response(),
            };
            (response, Value::Null)
        }
        _ => {
            let response_body = match deadline {
                Some(deadline) => tokio::select! {
                    biased;
                    _ = sleep_until(deadline) => return Ok(Body::from_stream(futures_lite::stream::once(
                        Err::<Bytes, _>(Error::from(ErrorKind::ConnectionAborted))
                    )).into_response()),
                    chunk = body.next(), if deadline > Instant::now() => chunk,
                },
                None => body.next().await,
            }
                .transpose()
                .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?
                .unwrap_or_else(|| response::wrap(true, None, data));
            let body = utils::get_compress_json(&command.encoding, &response_body)
                .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?;
            (
                (status, response_headers, Body::from(body)).into_response(),
                response_body,
            )
        }
    };

    if let Some(id) = guard.id() {
        let mut log = RequestLog {
            protocol,
            status: response.status().as_u16(),
            payload: Some(service::build_http_payload(
                &parts.headers,
                request_body_info,
                response.headers(),
                response_body,
            )),
            ..Default::default()
        };
        if command.stream.is_none()
            || parts.method == axum::http::Method::HEAD
            || matches!(
                response.status(),
                StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED
            )
        {
            log.outcome = Some(Outcome::Completed);
        }
        guard.upsert_log_event(LogEvent::Update(log)).await;
        response.headers_mut().insert(
            "yaniko-request-id",
            HeaderValue::from_str(&id.to_string())
                .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?,
        );
    }
    Ok(response)
}
