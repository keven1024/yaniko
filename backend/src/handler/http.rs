use std::collections::HashMap;
use std::{convert::Infallible, time::Duration};

use crate::config::get_config;
use crate::utils;
use async_stream::stream;
use axum::body::{to_bytes, Body};
use axum::extract::Request;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use axum::{
    http::StatusCode,
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse,
    },
    Json,
};
use rand::prelude::IndexedRandom;
use serde::Serialize;
use serde_json::json;
use tokio::time::sleep;

#[derive(Serialize)]
pub struct DataBody {
    pub r#type: String,
    pub content: serde_json::Value,
}

impl Default for DataBody {
    fn default() -> Self {
        Self {
            r#type: "none".to_owned(),
            content: serde_json::Value::Null,
        }
    }
}

#[derive(Serialize)]
pub struct HttpResponse {
    pub success: bool,
    pub data: serde_json::Value,
}

pub async fn handle_http(req: Request) -> impl IntoResponse {
    let command: utils::Command =
        utils::parse_command(req.uri().path()).unwrap_or_else(|err| panic!("{}", err));

    if !command.delay.is_empty() {
        let delay = {
            let mut rng = rand::rng();
            if command.body.len() != command.delay.len() {
                command.delay.choose(&mut rng).copied().unwrap_or_default()
            } else {
                command.delay.first().copied().unwrap_or_default()
            }
        };
        sleep(Duration::from_secs_f64(delay)).await;
    }

    let status = StatusCode::from_u16(command.status).unwrap_or(StatusCode::OK);
    let response_headers = HeaderMap::try_from(&command.headers).expect("parse header error");
    let data: serde_json::Value;
    if !command.body.is_empty() {
        if !command.stream {
            let body_str = {
                let mut rng = rand::rng();
                command.body.choose(&mut rng).cloned().unwrap_or_default()
            };
            let body_json = serde_json::from_str::<serde_json::Value>(&body_str);
            if body_json.is_ok() {
                return (
                    status,
                    response_headers,
                    Json(HttpResponse {
                        success: true,
                        data: body_json.unwrap(),
                    }),
                )
                    .into_response();
            } else {
                return (status, response_headers, body_str).into_response();
            }
        }
    }

    let (parts, body) = req.into_parts();
    let Parts {
        method,
        uri,
        headers,
        ..
    } = parts;

    let cfg = get_config();

    let response_body = parse_body(&headers, body).await.expect("parse body error");
    data = json!({
                "method": method.to_string(),
                "url": format!(
                    "{}{}",
                    cfg.url.trim_end_matches('/').to_string(),
                    uri.path_and_query()
                        .map(|value| value.as_str())
                        .unwrap_or("")
                ),
                "path": uri.path().to_string(),
                "params": parse_params(uri.query().unwrap_or_default()),
                "headers": parse_headers(&headers),
                "body": response_body,
    });
    return (
        status,
        response_headers,
        Json(HttpResponse {
            success: true,
            data: data,
        }),
    )
        .into_response();
}

pub fn parse_params(params: &str) -> HashMap<String, Vec<String>> {
    let mut result: HashMap<String, Vec<String>> = HashMap::new();

    for param in params.split("&") {
        if let Some((key, value)) = param.split_once('=') {
            result
                .entry(key.to_string())
                .or_default()
                .push(value.to_string());
        }
    }
    return result;
}

pub fn parse_headers(header: &HeaderMap<HeaderValue>) -> HashMap<String, String> {
    header
        .iter()
        .filter_map(|(name, value)| {
            Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned()))
        })
        .collect()
}

pub async fn parse_body(headers: &HeaderMap<HeaderValue>, body: Body) -> Result<DataBody, String> {
    let (content_type, content_length) =
        match (headers.get(CONTENT_TYPE), headers.get(CONTENT_LENGTH)) {
            (Some(content_type), Some(content_length)) => (content_type, content_length),
            _ => return Ok(DataBody::default()),
        };

    let cfg = get_config();
    let mime_type: mime::Mime = content_type
        .to_str()
        .map_err(|err| err.to_string())?
        .parse()
        .map_err(|err| format!("invalid Content-Type: {err}"))?;

    let body_size = content_length
        .to_str()
        .ok()
        .and_then(|value| value.parse::<usize>().ok());

    if body_size.is_some_and(|size| size > cfg.max_body_size) {
        return Err("body大小超过最大限制".to_owned());
    }
    let bytes = to_bytes(body, cfg.max_body_size)
        .await
        .map_err(|err| format!("读取body失败: {err}"))?;

    Ok(match (mime_type.type_(), mime_type.subtype()) {
        (mime::APPLICATION, mime::JSON) => DataBody {
            r#type: "json".to_owned(),
            content: serde_json::from_slice::<serde_json::Value>(&bytes)
                .unwrap_or(serde_json::Value::Null),
        },

        (mime::TEXT, mime::PLAIN | mime::HTML) => DataBody {
            r#type: "text".to_owned(),
            content: serde_json::Value::String(String::from_utf8_lossy(&bytes).into_owned()),
        },

        (mime::MULTIPART, mime::FORM_DATA) => DataBody {
            r#type: "multipart".to_owned(),
            content: json!(utils::parse_multipart_body(mime_type, bytes).await?),
        },
        (mime::APPLICATION, mime::WWW_FORM_URLENCODED) => DataBody {
            r#type: "form".to_owned(),
            content: utils::parse_urlencoded_body(&bytes),
        },
        _ => DataBody {
            r#type: "none".to_owned(),
            content: serde_json::Value::Null,
        },
    })
}
