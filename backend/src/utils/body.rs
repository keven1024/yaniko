use std::collections::HashMap;

use crate::config::get_config;
use axum::body::{Body, Bytes};
use multer::{Constraints, Multipart, SizeLimit};
use serde_json::json;

pub async fn parse_multipart_body(
    content_type: mime::Mime,
    bytes: Bytes,
) -> Vec<serde_json::Value> {
    let cfg = get_config();
    let boundary = multer::parse_boundary(content_type)
        .map_err(|err| err.to_string())
        .expect("parse_boundary error");
    let constraints =
        Constraints::new().size_limit(SizeLimit::new().whole_stream(cfg.max_body_size as u64));
    let mut multipart =
        Multipart::with_constraints(Body::from(bytes).into_data_stream(), boundary, constraints);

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
    return content;
}

pub fn parse_urlencoded_body(bytes: &[u8]) -> serde_json::Value {
    let mut content: HashMap<String, Vec<String>> = HashMap::new();

    for (key, value) in form_urlencoded::parse(bytes) {
        content
            .entry(key.into_owned())
            .or_default()
            .push(value.into_owned());
    }

    json!(content)
}
