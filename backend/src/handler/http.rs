use std::collections::HashMap;

use crate::config::get_config;
use crate::utils;
use axum::body::{to_bytes, Body};
use axum::extract::Request;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use serde_json::json;
use tokio::time::{sleep, Duration};

#[derive(Serialize)]
pub struct Data {
    pub method: String,
    pub url: String,
    pub path: String,
    pub params: HashMap<String, Vec<String>>,
    pub headers: HashMap<String, String>,
    pub body: DataBody,
}
#[derive(Serialize)]
pub struct DataBody {
    pub r#type: String,
    pub content: serde_json::Value,
}

#[derive(Serialize)]
pub struct HttpResponse {
    pub success: bool,
    pub data: Data,
}

pub async fn handle_http(req: Request) -> impl IntoResponse {
    let command: utils::Command =
        utils::parse_command(req.uri().path()).unwrap_or_else(|err| panic!("{}", err));

    if command.delay > 0 {
        sleep(Duration::from_secs(command.delay)).await;
    }

    let (parts, body) = req.into_parts();
    let Parts {
        method,
        uri,
        headers,
        ..
    } = parts;

    let cfg = get_config();
    let status = StatusCode::from_u16(command.status).unwrap_or(StatusCode::OK);
    let response_headers = HeaderMap::try_from(&command.headers).expect("parse header error");
    if !command.body.is_empty() {
        return (status, response_headers, command.body).into_response();
    }

    let response_body = parse_body(&headers, body).await;

    return (
        status,
        response_headers,
        Json(HttpResponse {
            success: true,
            data: Data {
                method: method.to_string(),
                url: format!(
                    "{}{}",
                    cfg.url.trim_end_matches('/').to_string(),
                    uri.path_and_query()
                        .map(|value| value.as_str())
                        .unwrap_or("")
                ),
                path: uri.path().to_string(),
                params: parse_params(uri.query().unwrap_or_default()),
                headers: parse_headers(&headers),
                body: response_body,
            },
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

pub async fn parse_body(headers: &HeaderMap<HeaderValue>, body: Body) -> DataBody {
    let cfg = get_config();
    let body_size = headers
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok()?.parse::<usize>().ok());

    if body_size.is_some_and(|size| size > cfg.max_body_size) {
        panic!("body大小超过最大限制");
    }
    let bytes = to_bytes(body, cfg.max_body_size)
        .await
        .expect("读取body失败");

    let content_type: mime::Mime = headers
        .get(CONTENT_TYPE)
        .ok_or("missing Content-Type")
        .unwrap()
        .to_str()
        .unwrap()
        .parse()
        .unwrap();

    match (content_type.type_(), content_type.subtype()) {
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
            content: json!(utils::parse_multipart_body(content_type, bytes)
                .await
                .expect("parse multipart body error")),
        },
        (mime::APPLICATION, mime::WWW_FORM_URLENCODED) => DataBody {
            r#type: "form".to_owned(),
            content: utils::parse_urlencoded_body(&bytes),
        },
        _ => DataBody {
            r#type: "none".to_owned(),
            content: serde_json::Value::Null,
        },
    }
}
