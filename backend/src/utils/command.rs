use crate::utils;
use axum::http::header::CONTENT_ENCODING;
use serde::Deserialize;
use std::{collections::HashMap, error::Error};

fn parse_command<T, F>(path: &str, callback: F) -> Result<T, Box<dyn Error>>
where
    T: Default,
    F: Fn(T, &str, Vec<&str>) -> Result<T, Box<dyn Error>>,
{
    let mut result: T = T::default();

    for chunk in utils::split_unescaped(path, '/') {
        let mut parts = utils::split_unescaped(chunk, ':');
        let cmd = parts.next().ok_or("failed to get command value")?; // split always returns at least one element
        let args: Vec<String> = parts.map(utils::clean_unescape).collect::<Result<_, _>>()?;
        result = callback(result, cmd, args.iter().map(String::as_str).collect())?
    }
    Ok(result)
}

fn parse_body_cmd(args: Vec<&str>) -> Result<Vec<String>, Box<dyn Error>> {
    if args.is_empty() {
        return Err("missing body value".into());
    }
    Ok(args.into_iter().map(str::to_owned).collect())
}

fn parse_delay_cmd(args: Vec<&str>) -> Result<Vec<f64>, Box<dyn Error>> {
    if args.is_empty() {
        return Err("missing delay value".into());
    }
    Ok(args
        .into_iter()
        .map(|value| -> Result<f64, Box<dyn Error>> {
            let mut delay = value.parse::<f64>()?;

            if !delay.is_finite() || delay < 0.0 {
                return Err("delay must be a non-negative finite number".into());
            }
            delay = (delay * 10.0).round() / 10.0;

            Ok(delay)
        })
        .collect::<Result<Vec<f64>, Box<dyn Error>>>()?)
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
pub fn parse_http_command(path: &str) -> Result<HttpCommand, Box<dyn Error>> {
    parse_command::<HttpCommand, _>(
        path,
        |mut result: HttpCommand, cmd: &str, args: Vec<&str>| {
            match cmd {
                "b" | "body" => result.body = parse_body_cmd(args)?,
                "c" | "code" => {
                    if let Some(&code) = args.first() {
                        let status = code.parse::<u16>()?;

                        if !(200..=599).contains(&status) {
                            return Err("HTTP status code must be between 200 and 599".into());
                        }
                        result.status = status
                    }
                }
                "d" | "delay" => result.delay = parse_delay_cmd(args)?,
                "e" | "encoding" => {
                    let mut value: &str = *args.first().ok_or("missing encoding value")?;
                    vec!["gzip", "deflate", "br", "zstd", "identity", "none"]
                        .contains(&value)
                        .ok_or("invalid encoding value")?;
                    if value == "none" {
                        value = "identity";
                    }
                    result
                        .headers
                        .insert(CONTENT_ENCODING.to_string(), value.to_owned());
                    result.encoding = value.to_owned()
                }
                "h" | "header" => {
                    let k = *args.first().ok_or("missing header key")?;
                    let v = *args.get(1).ok_or("missing header value")?;
                    if k.is_empty() || v.is_empty() {
                        return Err("header key and value cannot be empty".into());
                    }
                    result.headers.insert(k.to_string(), v.to_string());
                }
                "sse" => {
                    result.stream = Some("sse".to_string());
                }
                "stream" => {
                    result.stream = Some("stream".to_string());
                }
                "s" | "script" => {
                    let id = args.first().ok_or("missing script id")?;
                    let script = crate::models::script::service::get(&id).await?;
                    result.script = script.source
                }
                _ => {}
            }
            Ok(result)
        },
    )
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

pub fn parse_ws_command(path: &str) -> Result<WsCommand, Box<dyn Error>> {
    parse_command::<WsCommand, _>(path, |mut result: WsCommand, cmd: &str, args: Vec<&str>| {
        match cmd {
            "b" | "body" => result.body = parse_body_cmd(args)?,
            "d" | "delay" => result.delay = parse_delay_cmd(args)?,
            _ => {}
        };
        Ok(result)
    })
}
