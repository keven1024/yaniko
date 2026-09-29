use std::collections::HashMap;
use std::{convert::Infallible, time::Duration};

use crate::config::get_config;
use crate::middleware::UserInfo;
use crate::utils;
use async_stream::stream;
use axum::body::{to_bytes, Body, Bytes};
use axum::extract::Request;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use axum::Extension;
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
use tokio::time::{sleep, Instant};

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

pub async fn handle_http(
    Extension(user_info): Extension<UserInfo>,
    req: Request,
) -> impl IntoResponse {
    let started_at = Instant::now();
    let command: utils::Command = utils::parse_command(req.uri().path()).unwrap();

    if !command.delay.is_empty() {
        let delay = calc_delay(&command, 0);
        sleep(Duration::from_secs_f64(delay)).await;
    }

    let status = StatusCode::from_u16(command.status).unwrap_or(StatusCode::OK);
    let mut response_headers = HeaderMap::try_from(&command.headers).expect("parse header error");
    let data: serde_json::Value;
    if !command.body.is_empty() {
        if command.stream.is_none() {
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
        "locale": user_info.locale,
        "duration_ms": started_at.elapsed().as_millis()
    });

    if command.stream.is_some() {
        response_headers.remove(CONTENT_LENGTH);
        let body: Vec<serde_json::Value> = if !command.body.is_empty() {
            command.body.iter().map(|v| json!(v)).collect()
        } else {
            data.as_object()
                .map(|object| {
                    object
                        .iter()
                        .map(|(k, v)| json!({ (k.to_owned()): v }))
                        .collect()
                })
                .unwrap_or_default()
        };
        match command.stream.as_deref() {
            Some("sse") => {
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                             let delay = calc_delay(&command,index);
                             sleep(Duration::from_secs_f64(delay)).await;
                        }
                        match chunk{
                           serde_json::Value::Object(obj) =>{
                                yield Event::default().json_data(obj);
                           }
                            _=>{
                                yield Ok::<Event, axum::Error>(Event::default().data(chunk.to_string()));
                            }
                        }
                    }
                };
                return Sse::new(body_stream)
                    .keep_alive(
                        KeepAlive::new()
                            .interval(Duration::from_secs(15))
                            .text("keep-alive"),
                    )
                    .into_response();
            }
            Some("stream") => {
                let body_stream = stream! {
                    for (index, chunk) in body.into_iter().enumerate() {
                        if index > 0 {
                             let delay = calc_delay(&command,index);
                             sleep(Duration::from_secs_f64(delay)).await;
                        }
                        yield Ok::<Bytes, Infallible>(Bytes::from(chunk.to_string()));
                    }
                };
                return (status, response_headers, Body::from_stream(body_stream)).into_response();
            }
            _ => {}
        }
    }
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

fn calc_delay(command: &utils::Command, index: usize) -> f64 {
    let mut rng = rand::rng();
    if command.body.len() != command.delay.len() {
        command.delay.choose(&mut rng).copied().unwrap_or_default()
    } else {
        command.delay.get(index).copied().unwrap_or_default()
    }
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
