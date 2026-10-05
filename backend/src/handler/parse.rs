use crate::config::get_config;
use crate::utils;
use axum::body::{Body, to_bytes};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue};
use rand::prelude::IndexedRandom;
use serde_json::{Value, json};
use std::collections::HashMap;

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

pub async fn parse_body(headers: &HeaderMap<HeaderValue>, body: Body) -> Result<Value, String> {
    let (content_type, content_length) =
        match (headers.get(CONTENT_TYPE), headers.get(CONTENT_LENGTH)) {
            (Some(content_type), Some(content_length)) => (content_type, content_length),
            _ => return Ok(Value::Null),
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
            "content": json!(utils::parse_multipart_body(mime_type, bytes).await?),
        }),
        (mime::APPLICATION, mime::WWW_FORM_URLENCODED) => json!({
            "type": "form".to_owned(),
            "content": utils::parse_urlencoded_body(&bytes),
        }),
        _ => json!(Value::Null),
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
