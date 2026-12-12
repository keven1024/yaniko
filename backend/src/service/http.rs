use crate::{
    repo::script,
    utils::{self, CommandError},
};
use axum::http::header::CONTENT_ENCODING;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;

use super::script::execute_script;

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

pub fn parse_encoding(value: &str) -> Result<String, CommandError> {
    if !["gzip", "deflate", "br", "zstd", "identity", "none"].contains(&value) {
        return Err("invalid encoding value".into());
    }

    Ok(if value == "none" {
        "identity".to_owned()
    } else {
        value.to_owned()
    })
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
                    let value = args.into_iter().next().ok_or("missing encoding value")?;
                    let value = parse_encoding(&value)?;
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
                    let script = script::get_by_id(id).await?.ok_or("script not found")?;
                    result.script = script.source
                }
                _ => {}
            }
            Ok(result)
        },
    )
    .await
}

pub async fn execute_script_http_command<P>(
    mut command: HttpCommand,
    props: P,
) -> Result<HttpCommand, Box<dyn Error + Send + Sync>>
where
    P: Serialize + Send + 'static,
{
    if command.script.is_empty() {
        return Ok(command);
    }
    let result: HttpCommand = execute_script(command.script.clone(), props).await?;

    if !result.body.is_empty() {
        command.body = result.body;
    }

    if !result.delay.is_empty() {
        command.delay = result.delay;
    }

    if (200..=599).contains(&result.status) {
        command.status = result.status;
    }

    if !result.headers.is_empty() {
        command.headers = result.headers;
    }

    let encoding = parse_encoding(&result.encoding)?;
    command
        .headers
        .insert(CONTENT_ENCODING.to_string(), encoding.clone());
    command.encoding = encoding;

    Ok(command)
}
