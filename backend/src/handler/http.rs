use crate::domain::request_log::{Model as RequestLog, Outcome, Protocol};
use crate::handler::response;
use crate::infra::get_db;
use crate::middleware::{IPInfo, cookie::UserInfo};
use crate::repo::{RequestInteractionRepo, RequestLogRepo};
use crate::service::{self, BodyStream};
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
    let db = get_db();
    let log_repo = RequestLogRepo::new(db);
    let interaction_repo = RequestInteractionRepo::new(db);

    let path = percent_decode_str(req.uri().path()).decode_utf8_lossy();
    let mut command = service::parse_http_command(path.as_ref())
        .await
        .map_err(|e| response::error(StatusCode::BAD_REQUEST, e))?;

    let (parts, body) = req.into_parts();
    let request_body_info = service::parse_body(&parts.headers, body)
        .await
        .map_err(|e| response::error(StatusCode::BAD_REQUEST, e))?;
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
            .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    }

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
    // 主日志写入成功后启用守卫，流式响应持有它直到流结束或被取消。
    let guard = service::RequestGuard::new(started_at, log_repo, interaction_repo);
    let protocol = if request_body_info["type"] == "grpc" {
        Protocol::Grpc
    } else if command.stream.as_deref() == Some("sse") {
        Protocol::Sse
    } else {
        Protocol::Http
    };
    if let Err(error) = guard
        .create_request_log(RequestLog {
            session_id: user_info.session_id,
            ip: ip_info.ip,
            method: parts.method.to_string(),
            path: parts.uri.path().to_owned(),
            protocol,
            status: status.as_u16(),
            ..Default::default()
        })
        .await
    {
        tracing::warn!(%error, "failed to initialize request log");
    }
    let deadline = command.abort.map(|abort| started_at + abort);
    let (mut response, response_body) = match command.stream.as_deref() {
        Some(kind @ ("sse" | "stream")) => {
            let guard = guard.clone();
            let response = if kind == "sse" {
                (
                    status,
                    response_headers,
                    service::sse_response(body, guard, deadline, command.keep_alive),
                )
                    .into_response()
            } else {
                let stream = service::stream_response(body, guard, &command.encoding, deadline)
                    .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?;
                (status, response_headers, stream).into_response()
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

    let payload = service::build_http_payload(
        &parts.headers,
        request_body_info,
        response.headers(),
        response_body,
    );
    let completed = !matches!(command.stream.as_deref(), Some("sse" | "stream"))
        || parts.method == axum::http::Method::HEAD
        || matches!(status, StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED);
    if let Some(id) = guard
        .update_request_log(completed.then_some(Outcome::Completed), Some(payload))
        .await
    {
        response.headers_mut().insert(
            "yaniko-request-id",
            HeaderValue::from_str(&id.to_string())
                .map_err(|e| response::error(StatusCode::INTERNAL_SERVER_ERROR, e))?,
        );
    }
    Ok(response)
}
