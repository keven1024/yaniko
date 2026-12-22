use super::script::{ScriptResult, execute_script};
use crate::{
    infra::get_db,
    repo::ScriptRepo,
    service::{BodyStream, get_body_chunks, to_body_stream},
    utils::{self, CommandError},
};
use axum::http::header::CONTENT_ENCODING;
use rand::prelude::IndexedRandom;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::error::Error;
use std::time::Duration;

#[derive(Debug)]
pub struct HttpCommand {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<String>,
    pub abort: Option<Duration>,
    pub keep_alive: Duration,
    pub delay: Vec<Duration>,
    pub stream: Option<String>,
    pub encoding: String,
    pub script: String,
}

impl HttpCommand {
    pub fn build_body_stream(&mut self, data: &Value) -> BodyStream<Value> {
        let chunks = if self.stream.is_some() {
            get_body_chunks(&self.body, data)
        } else {
            self.body
                .choose(&mut rand::rng())
                .cloned()
                .map(Value::String)
                .into_iter()
                .collect()
        };
        to_body_stream(chunks, std::mem::take(&mut self.delay))
    }
}

impl Default for HttpCommand {
    fn default() -> Self {
        Self {
            status: 200,
            headers: HashMap::new(),
            body: Vec::new(),
            abort: None,
            keep_alive: Duration::from_secs(15),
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
                "a" | "abort" => {
                    result.abort = Some(match args.len() {
                        0 => Duration::ZERO,
                        1 => utils::parse_duration_cmd(args)?[0],
                        _ => return Err("abort accepts at most one duration".into()),
                    });
                }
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
                "d" | "delay" => result.delay = utils::parse_duration_cmd(args)?,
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
                "ka" | "keepalive" => {
                    if args.len() != 1 {
                        return Err("keepalive requires exactly one duration".into());
                    }
                    result.keep_alive = utils::parse_duration_cmd(args)?[0];
                }
                "sse" => {
                    result.stream = Some("sse".to_string());
                }
                "stream" => {
                    result.stream = Some("stream".to_string());
                }
                "s" | "script" => {
                    let id = args.first().ok_or("missing script id")?;
                    let script = ScriptRepo::new(get_db())
                        .get_by_id(id)
                        .await?
                        .ok_or("script not found")?;
                    result.script = script.source
                }
                _ => {}
            }
            Ok(result)
        },
    )
    .await
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct ScriptHttpResponse {
    status: Option<u16>,
    headers: HashMap<String, String>,
    body: Value,
    encoding: Option<String>,
}

pub async fn execute_script_http_command(
    command: &mut HttpCommand,
    body: &mut BodyStream<Value>,
    data: &Value,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let result = match execute_script::<ScriptHttpResponse, Value>(
        std::mem::take(&mut command.script),
        data.clone(),
    )
    .await?
    {
        ScriptResult::Value(result) => result,
        ScriptResult::Stream(events) => {
            command.stream.get_or_insert_with(|| "sse".into());
            *body = events;
            return Ok(());
        }
    };

    if let Some(status @ 200..=599) = result.status {
        command.status = status;
    }
    if !result.headers.is_empty() {
        command.headers = result.headers;
    }
    if let Some(encoding) = result.encoding {
        command.encoding = parse_encoding(&encoding)?;
    }
    command
        .headers
        .insert(CONTENT_ENCODING.to_string(), command.encoding.clone());
    *body = to_body_stream(vec![result.body], std::mem::take(&mut command.delay));
    Ok(())
}
