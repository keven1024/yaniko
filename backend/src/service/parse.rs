use crate::config::get_config;
use crate::utils;
use axum::body::HttpBody;
use axum::body::{Body, to_bytes};
use axum::http::header::{CONTENT_ENCODING, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue};
use humansize::{BINARY, format_size};
use rand::prelude::IndexedRandom;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::error::Error;

pub fn parse_params(params: &str) -> Value {
    let mut result = serde_json::Map::new();

    for param in params.split("&") {
        if let Some((key, value)) = param.split_once('=') {
            let value = value.to_owned();

            match result.get(key) {
                // 第二次出现：String 转成数组
                Some(Value::String(old)) => {
                    result.insert(
                        key.to_owned(),
                        Value::Array(vec![Value::String(old.to_owned()), Value::String(value)]),
                    );
                    // old = Value::Array(vec![Value::String(old.to_string()), Value::String(value)]);
                }
                // 第三次及以后：继续追加
                Some(Value::Array(values)) => {
                    let mut new_values = values.clone();
                    new_values.push(Value::String(value));
                    result.insert(key.to_owned(), Value::Array(new_values));
                }
                _ => {
                    result.insert(key.to_owned(), Value::String(value));
                }
            }
        }
    }
    return Value::Object(result);
}

pub fn parse_headers(header: &HeaderMap<HeaderValue>) -> HashMap<String, String> {
    header
        .iter()
        .filter_map(|(name, value)| {
            Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned()))
        })
        .collect()
}

pub async fn parse_body(
    headers: &HeaderMap<HeaderValue>,
    body: Body,
) -> Result<Value, Box<dyn Error>> {
    let cfg = get_config();
    let Some(content_type) = headers.get(CONTENT_TYPE) else {
        return Ok(Value::Null);
    };
    let mime_type: mime::Mime = content_type.to_str()?.parse()?;

    match body.size_hint().exact() {
        Some(size) => {
            if (size > u64::try_from(cfg.max_body_size).expect("parse config max_body_size err")) {
                return Err("Request body exceeds the maximum allowed size".into());
            }
        }
        None => {}
    };
    let bytes = to_bytes(body, cfg.max_body_size).await?;
    let bytes = match headers.get(CONTENT_ENCODING) {
        Some(encoding) => utils::get_decompress_byte(encoding.to_str()?, bytes.to_vec())?,
        None => bytes.to_vec(),
    };

    Ok(match (mime_type.type_(), mime_type.subtype()) {
        (mime::APPLICATION, subtype) if subtype.as_str().starts_with("grpc") => {
            let grpc_encoding = headers
                .get("grpc-encoding")
                .and_then(|value| value.to_str().ok());
            json!({ "type": "grpc", "content": utils::parse_grpc_body(&bytes, grpc_encoding)? })
        }
        (mime::APPLICATION, mime::JSON) => json!({
            "type": "json".to_owned(),
            "content": serde_json::from_slice::<serde_json::Value>(&bytes)
                .unwrap_or(serde_json::Value::Null),
        }),
        (mime::TEXT, mime::PLAIN | mime::HTML) => json!({
            "type": "text".to_owned(),
            "content": serde_json::Value::String(String::from_utf8_lossy(&bytes).into_owned()),
        }),

        (mime::MULTIPART, mime::FORM_DATA) => json!({
            "type": "multipart".to_owned(),
            "content": json!(utils::parse_multipart_body(mime_type, bytes.into()).await?),
        }),
        (mime::APPLICATION, mime::WWW_FORM_URLENCODED) => json!({
            "type": "form".to_owned(),
            "content": utils::parse_urlencoded_body(&bytes),
        }),
        _ => {
            if let Ok(mime) = utils::get_mime_form_byte(&bytes) {
                json!({
                    "type":"binary",
                    "mime_type":mime.mime_type,
                    "size": format!("{}",format_size(bytes.len(), BINARY)),
                    "ext":mime.ext
                })
            } else {
                json!(Value::Null)
            }
        }
    })
}

pub fn calc_delay(body: &Vec<String>, delay: &Vec<f64>, index: usize) -> f64 {
    let mut rng = rand::rng();
    if body.len() != delay.len() {
        delay.choose(&mut rng).copied().unwrap_or_default()
    } else {
        delay.get(index).copied().unwrap_or_default()
    }
}

pub fn get_body_chunks(body: &Vec<String>, data: &Value) -> Vec<Value> {
    if !body.is_empty() {
        body.iter().map(|v| json!(v)).collect()
    } else {
        data.as_object()
            .map(|object| {
                object
                    .iter()
                    .map(|(k, v)| json!({ (k.to_owned()): v }))
                    .collect()
            })
            .unwrap_or_default()
    }
}
