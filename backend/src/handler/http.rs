use crate::domain::request_log::Outcome;
use crate::handler::response;
use crate::middleware::{IPInfo, cookie::UserInfo};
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
    let guard = service::RequestGuard::new(started_at);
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
            (response, json!({"type": kind, "content": []}))
        }
        _ => {
            let (body, response_body) = render_response_body(
                body.next()
                    .await
                    .transpose()
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?,
                data,
                &command.encoding,
            )
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
            (
                (status, response_headers, Body::from(body)).into_response(),
                response_body,
            )
        }
    };

    match service::create_http_request_log(
        user_info.session_id,
        ip_info.ip,
        &parts,
        request_body_info,
        status,
        response.headers(),
        response_body,
    )
    .await
    {
        Ok(log) => {
            response.headers_mut().insert(
                "yaniko-request-id",
                HeaderValue::from_str(&log.id.to_string())
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?,
            );
            let _ = guard.id.set(log.id);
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

fn render_response_body(
    raw: Option<Value>,
    data: Value,
    encoding: &str,
) -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    let content = match raw {
        Some(Value::String(raw)) => {
            return Ok((
                utils::get_compress_str(encoding, &raw)?,
                json!({"type": "text", "content": raw}),
            ));
        }
        Some(value) => value,
        None => response::wrap(true, None, data),
    };
    Ok((
        utils::get_compress_json(encoding, &content)?,
        json!({"type": "json", "content": content}),
    ))
}
