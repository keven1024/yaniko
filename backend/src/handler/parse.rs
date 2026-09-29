use crate::config::get_config;
use crate::utils;
use axum::body::{to_bytes, Body};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue};
use serde::Serialize;
use serde_json::json;
use std::collections::HashMap;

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
        return Err("Request body exceeds the maximum allowed size".to_owned());
    }
    let bytes = to_bytes(body, cfg.max_body_size)
        .await
        .map_err(|err| err.to_string())?;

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
