use std::collections::HashMap;

use crate::config::get_config;
use crate::utils;
use axum::body::{to_bytes, Body};
use axum::extract::Request;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use axum::{http::StatusCode, Json};
use multer::{Constraints, Multipart, SizeLimit};
use serde::Serialize;
use serde_json::json;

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

pub async fn handle_http(req: Request) -> (StatusCode, HeaderMap, Json<HttpResponse>) {
    let command: utils::Command =
        utils::parse_command(req.uri().path()).unwrap_or_else(|err| panic!("{}", err));
    let (parts, body) = req.into_parts();
    let Parts {
        method,
        uri,
        headers,
        ..
    } = parts;

    let cfg = get_config();

    return (
        StatusCode::from_u16(command.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        HeaderMap::try_from(&command.headers).expect("parse header error"),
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
                body: parse_body(&headers, body).await,
            },
        }),
    );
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

        (mime::MULTIPART, mime::FORM_DATA) => {
            let boundary = multer::parse_boundary(content_type)
                .map_err(|err| err.to_string())
                .expect("parse_boundary error");
            let constraints = Constraints::new()
                .size_limit(SizeLimit::new().whole_stream(cfg.max_body_size as u64));
            let mut multipart = Multipart::with_constraints(
                Body::from(bytes).into_data_stream(),
                boundary,
                constraints,
            );

            let mut content: Vec<serde_json::Value> = Vec::new();

            while let Some(field) = multipart.next_field().await.expect("parse multipart error") {
                let name = field.name().unwrap_or_default().to_owned();
                let filename = field.file_name().map(str::to_owned);
                let field_content_type = field.content_type().map(ToString::to_string);

                let bytes = field
                    .bytes()
                    .await
                    .map_err(|err| err.to_string())
                    .expect("parse bytes error");

                if let Some(filename) = filename {
                    content.push(json!({
                        "name": name,
                        "filename": filename,
                        "mime_type": field_content_type,
                        "size": format!("{:.2} MB", bytes.len() as f64 / 1024.0 / 1024.0),
                    }));
                } else {
                    content.push(json!({
                        "name":name,
                        "value":serde_json::Value::String(String::from_utf8_lossy(&bytes).into_owned()),
                    }));
                }
            }

            return DataBody {
                r#type: "multipart".to_owned(),
                content: json!(content),
            };
        }

        _ => DataBody {
            r#type: "none".to_owned(),
            content: serde_json::Value::Null,
        },
    }
}
