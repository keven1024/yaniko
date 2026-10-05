use std::error::Error;

use crate::{config::get_config, utils};
use axum::body::{Body, Bytes};
use humansize::{BINARY, format_size};
use multer::{Constraints, Multipart, SizeLimit};
use serde_json::{Value, json};

pub async fn parse_multipart_body(
    content_type: mime::Mime,
    bytes: Bytes,
) -> Result<Vec<serde_json::Value>, Box<dyn Error>> {
    let cfg = get_config();
    let boundary = multer::parse_boundary(content_type)?;
    let constraints =
        Constraints::new().size_limit(SizeLimit::new().whole_stream(cfg.max_body_size as u64));
    let mut multipart =
        Multipart::with_constraints(Body::from(bytes).into_data_stream(), boundary, constraints);

    let mut content: Vec<serde_json::Value> = Vec::new();

    while let Some(field) = multipart.next_field().await? {
        let name: Value = field.name().unwrap_or_default().into();
        let filename: Value = field.file_name().unwrap_or_default().into();
        let field_content_type: Value = field
            .content_type()
            .map(ToString::to_string)
            .unwrap_or_default()
            .into();

        let bytes = field.bytes().await?;

        if let Ok(mime) = utils::get_mime_form_byte(&bytes) {
            content.push(json!({
                "type":"binary",
                "name": name,
                "file_name": filename,
                "content_type": field_content_type,
                "mime_type": mime.mime_type,
                "ext":mime.ext,
                "size": format!("{}",format_size(bytes.len(), BINARY)),
            }));
        } else {
            content.push(json!({
                "type":"text",
                "name":name,
                "value":serde_json::Value::String(String::from_utf8_lossy(&bytes).into_owned()),
            }));
        }
    }
    return Ok(content);
}

pub fn parse_urlencoded_body(bytes: &[u8]) -> serde_json::Value {
    let mut content = serde_json::Map::new();

    for (key, value) in form_urlencoded::parse(bytes) {
        let value = value.into_owned();
        match content.get(key.as_ref()) {
            // 第二次出现：String 转成数组
            Some(Value::String(old)) => {
                content.insert(
                    key.into_owned(),
                    Value::Array(vec![Value::String(old.to_owned()), Value::String(value)]),
                );
            }
            // 第三次及以后：继续追加
            Some(Value::Array(values)) => {
                let mut new_values = values.clone();
                new_values.push(Value::String(value));
                content.insert(key.into_owned(), Value::Array(new_values));
            }
            _ => {
                content.insert(key.into_owned(), Value::String(value));
            }
        }
    }

    json!(content)
}
