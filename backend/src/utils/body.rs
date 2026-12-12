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

pub fn parse_grpc_body(bytes: &[u8], grpc_encoding: Option<&str>) -> Result<Value, Box<dyn Error>> {
    let max_body_size = get_config().max_body_size;
    let mut messages = Vec::new();
    let mut offset = 0;

    while offset < bytes.len() {
        if bytes.len() - offset < 5 {
            return Err("Incomplete gRPC message header".into());
        }

        let compressed = match bytes[offset] {
            0 => false,
            1 => true,
            _ => return Err("Invalid gRPC compression flag".into()),
        };
        // 校验gRPC frame 声明的 payload 长度
        let length = u32::from_be_bytes(bytes[offset + 1..offset + 5].try_into()?) as usize;
        if length > max_body_size {
            return Err("gRPC message exceeds the maximum allowed size".into());
        }
        offset += 5;
        let end = offset + length;
        if end > bytes.len() {
            return Err("Incomplete gRPC message payload".into());
        }
        let payload = &bytes[offset..end];
        let payload = if compressed {
            utils::get_decompress_byte(
                grpc_encoding.ok_or("Compressed gRPC message is missing grpc-encoding")?,
                payload.to_vec(),
            )?
        } else {
            payload.to_vec()
        };

        messages.push(json!({
            "compressed": compressed,
            "fields": parse_protobuf_fields(&payload)?,
        }));
        offset = end;
    }

    Ok(json!({ "messages": messages }))
}

fn parse_protobuf_fields(bytes: &[u8]) -> Result<Value, Box<dyn Error>> {
    use protobuf_forensic_core::{Field, FieldValue, LenInterp, WireType};

    fn convert_fields(fields: &[Field]) -> Value {
        json!(
            fields
                .iter()
                .map(|field| {
                    let value = match &field.value {
                        FieldValue::Varint(value) => json!(value),
                        FieldValue::I64(value) => json!(value),
                        FieldValue::I32(value) => json!(value),
                        FieldValue::Len(value) => match &value.interp {
                            LenInterp::Message(fields) => convert_fields(fields),
                            LenInterp::Text(text) => json!(text),
                            LenInterp::Bytes => json!({ "bytes": value.raw.len() }),
                        },
                        FieldValue::Group(fields) => convert_fields(fields),
                    };
                    json!({
                        "number": field.number,
                        "wire_type": match field.wire_type {
                            WireType::Varint => "varint",
                            WireType::I64 => "fixed64",
                            WireType::Len => "length-delimited",
                            WireType::StartGroup => "start-group",
                            WireType::EndGroup => "end-group",
                            WireType::I32 => "fixed32",
                        },
                        "value": value,
                    })
                })
                .collect::<Vec<_>>()
        )
    }

    Ok(convert_fields(&protobuf_forensic_core::decode(bytes)?))
}
