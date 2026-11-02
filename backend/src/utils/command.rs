use crate::utils;
use axum::http::header::CONTENT_ENCODING;
use serde::Deserialize;
use std::{collections::HashMap, error::Error, future::Future};

type CommandError = Box<dyn Error + Send + Sync>;

async fn parse_command<T, F, Fut>(path: &str, callback: F) -> Result<T, CommandError>
where
    T: Default,
    F: Fn(T, String, Vec<String>) -> Fut,
    Fut: Future<Output = Result<T, CommandError>> + Send,
{
    let mut result: T = T::default();

    for chunk in utils::split_unescaped(path, '/') {
        let mut parts = utils::split_unescaped(chunk, ':');
        let cmd = parts.next().ok_or("failed to get command value")?; // split always returns at least one element
        let args: Vec<String> = parts.map(utils::clean_unescape).collect::<Result<_, _>>()?;
        result = callback(result, cmd.to_owned(), args).await?
    }
    Ok(result)
}

fn parse_body_cmd(args: Vec<String>) -> Result<Vec<String>, CommandError> {
    if args.is_empty() {
        return Err("missing body value".into());
    }
    Ok(args)
}

fn parse_delay_cmd(args: Vec<String>) -> Result<Vec<f64>, CommandError> {
    if args.is_empty() {
        return Err("missing delay value".into());
    }
    Ok(args
        .into_iter()
        .map(|value| -> Result<f64, CommandError> {
            let mut delay = value.parse::<f64>()?;

            if !delay.is_finite() || delay < 0.0 {
                return Err("delay must be a non-negative finite number".into());
            }
            delay = (delay * 10.0).round() / 10.0;

            Ok(delay)
        })
        .collect::<Result<Vec<f64>, CommandError>>()?)
}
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
    parse_command::<HttpCommand, _, _>(
        path,
        |mut result: HttpCommand, cmd: String, args: Vec<String>| async move {
            match cmd.as_str() {
                "b" | "body" => result.body = parse_body_cmd(args)?,
                "c" | "code" => {
                    if let Some(code) = args.first() {
                        let status = code.parse::<u16>()?;

                        if !(200..=599).contains(&status) {
                            return Err("HTTP status code must be between 200 and 599".into());
                        }
                        result.status = status
                    }
                }
                "d" | "delay" => result.delay = parse_delay_cmd(args)?,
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

#[derive(Deserialize, Debug)]
#[serde(default)]
pub struct WsCommand {
    pub body: Vec<String>,
    pub delay: Vec<f64>,
}

impl Default for WsCommand {
    fn default() -> Self {
        Self {
            body: Vec::new(),
            delay: Vec::new(),
        }
    }
}

pub async fn parse_ws_command(path: &str) -> Result<WsCommand, CommandError> {
    parse_command::<WsCommand, _, _>(
        path,
        |mut result: WsCommand, cmd: String, args: Vec<String>| async move {
            match cmd.as_str() {
                "b" | "body" => result.body = parse_body_cmd(args)?,
                "d" | "delay" => result.delay = parse_delay_cmd(args)?,
                _ => {}
            };
            Ok(result)
        },
    )
    .await
}
