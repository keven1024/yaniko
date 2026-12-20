use super::parse_headers;
use crate::{
    domain::request_log::{Model as RequestLog, Protocol},
    repo::request_log,
};
use axum::http::{HeaderMap, StatusCode, request::Parts};
use serde_json::{Value, json};
use std::error::Error;

pub async fn create_http_request_log(
    session_id: String,
    ip: String,
    parts: &Parts,
    request_body: Value,
    status: StatusCode,
    response_headers: &HeaderMap,
    response_body: Value,
) -> Result<RequestLog, Box<dyn Error + Send + Sync>> {
    request_log::create(RequestLog {
        session_id,
        method: parts.method.to_string(),
        protocol: if request_body["type"] == "grpc" {
            Protocol::Grpc
        } else if response_body["type"] == "sse" {
            Protocol::Sse
        } else {
            Protocol::Http
        },
        status: status.as_u16(),
        path: parts.uri.path().to_owned(),
        ip,
        payload: json!({
            "request": {
                "header": parse_headers(&parts.headers),
                "body": request_body,
            },
            "respond": {
                "header": parse_headers(response_headers),
                "body": response_body,
            },
        }),
        ..Default::default()
    })
    .await
}
