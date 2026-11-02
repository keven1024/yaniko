use crate::utils::{self, CommandError};
use axum::http::header::CONTENT_ENCODING;
use serde::Deserialize;
use std::{collections::HashMap, error::Error};

#[derive(Deserialize, Debug)]
#[serde(default)]
pub struct HttpCommand {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<String>,
    pub delay: Vec<f64>,
    pub stream: Option<String>,
    pub encoding: String,
    pub script: String,
}

impl Default for HttpCommand {
    fn default() -> Self {
        Self {
            status: 200,
            headers: HashMap::new(),
            body: Vec::new(),
            delay: Vec::new(),
            stream: None,
            encoding: "identity".to_owned(), // 不压缩
            script: String::new(),
        }
    }
}

pub async fn parse_http_command(path: &str) -> Result<HttpCommand, CommandError> {
    utils::parse_command::<HttpCommand, _, _>(
        path,
        |mut result: HttpCommand, cmd: String, args: Vec<String>| async move {
            match cmd.as_str() {
                "b" | "body" => result.body = utils::parse_body_cmd(args)?,
                "c" | "code" => {
                    if let Some(code) = args.first() {
                        let status = code.parse::<u16>()?;

                        if !(200..=599).contains(&status) {
                            return Err("HTTP status code must be between 200 and 599".into());
                        }
                        result.status = status
                    }
                }
                "d" | "delay" => result.delay = utils::parse_delay_cmd(args)?,
                "e" | "encoding" => {
                    let mut value = args.into_iter().next().ok_or("missing encoding value")?;
                    if !["gzip", "deflate", "br", "zstd", "identity", "none"]
                        .contains(&value.as_str())
                    {
                        return Err("invalid encoding value".into());
                    }
                    if value == "none" {
                        value = "identity".to_owned();
                    }
                    result
                        .headers
                        .insert(CONTENT_ENCODING.to_string(), value.clone());
                    result.encoding = value
                }
                "h" | "header" => {
                    let k = args.first().ok_or("missing header key")?;
                    let v = args.get(1).ok_or("missing header value")?;
                    if k.is_empty() || v.is_empty() {
                        return Err("header key and value cannot be empty".into());
                    }
                    result.headers.insert(k.clone(), v.clone());
                }
                "sse" => {
                    result.stream = Some("sse".to_string());
                }
                "stream" => {
                    result.stream = Some("stream".to_string());
                }
                "s" | "script" => {
                    let id = args.first().ok_or("missing script id")?;
                    let script = crate::models::script::service::get(id).await?;
                    result.script = script.source
                }
                _ => {}
            }
            Ok(result)
        },
    )
    .await
}
