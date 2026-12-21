use crate::domain::request_log::Outcome;
use crate::handler::response;
use crate::infra::get_db;
use crate::middleware::{IPInfo, cookie::UserInfo};
use crate::repo::{RequestInteractionRepo, RequestLogRepo};
use crate::service::{self, BodyStream};
use crate::utils;
use axum::{
    Extension,
    body::Body,
    extract::Request,
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE},
    },
    response::IntoResponse,
};
use futures_lite::StreamExt;
use json_patch::merge;
use percent_encoding::percent_decode_str;
use serde_json::{Value, json};
use tokio::time::Instant;

pub async fn handle_http(
    Extension(user_info): Extension<UserInfo>,
    Extension(ip_info): Extension<IPInfo>,
    req: Request,
) -> impl IntoResponse {
    let started_at = Instant::now();
    let db = get_db();
    let log_repo = RequestLogRepo::new(db);
    let interaction_repo = RequestInteractionRepo::new(db);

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
    let guard = service::RequestGuard::new(started_at, log_repo, interaction_repo);
    let protocol = if request_body_info["type"] == "grpc" {
        Protocol::Grpc
    } else if command.stream.as_deref() == Some("sse") {
        Protocol::Sse
    } else {
        Protocol::Http
    };
    if let Err(error) = guard
        .upsert_http_request_log(
            user_info.session_id.clone(),
            ip_info.ip.clone(),
            &parts,
            protocol.clone(),
            status,
            Value::Null,
        )
        .await
    {
        tracing::warn!(%error, "failed to initialize request log");
    }
    let (mut response, response_body) = match command.stream.as_deref() {
        Some(kind @ ("sse" | "stream")) => {
            let guard = guard.clone();
            let response = if kind == "sse" {
                (status, response_headers, service::sse_response(body, guard)).into_response()
            } else {
                let stream = service::stream_response(body, guard, &command.encoding)
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
                (status, response_headers, stream).into_response()
            };
            (response, Value::Null)
        }
        _ => {
            let response_body = body
                .next()
                .await
                .transpose()
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                .unwrap_or_else(|| response::wrap(true, None, data));
            let body = utils::get_compress_json(&command.encoding, &response_body)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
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
    match guard
        .upsert_http_request_log(
            user_info.session_id,
            ip_info.ip,
            &parts,
            protocol,
            status,
            payload,
            completed.then_some(Outcome::Completed),
        )
        .await
    {
        Ok(log) => {
            response.headers_mut().insert(
                "yaniko-request-id",
                HeaderValue::from_str(&log.id.to_string())
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?,
            );
        }
        Err(error) => tracing::warn!(%error, "failed to save request log"),
    }
    if !matches!(command.stream.as_deref(), Some("sse" | "stream"))
        || parts.method == axum::http::Method::HEAD
        || matches!(status, StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED)
    {
        guard.finish(Outcome::Completed).await;
    }
    Ok::<_, (StatusCode, String)>(response)
}
