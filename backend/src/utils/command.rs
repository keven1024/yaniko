use crate::utils;
use axum::http::header::CONTENT_ENCODING;
use serde::Deserialize;
use std::collections::HashMap;

fn parse_command<T, F>(path: &str, callback: F) -> Result<T, String>
where
    T: Default,
    F: Fn(T, &str, Vec<&str>) -> Result<T, String>,
{
    let mut result: T = T::default();

    for chunk in utils::split_unescaped(path, '/') {
        let mut parts = utils::split_unescaped(chunk, ':');
        let cmd = parts.next().ok_or("failed to get command value")?; // split always returns at least one element
        let args: Vec<&str> = parts.collect();
        result = callback(result, cmd, args)?
    }
    Ok(result)
}

fn parse_body_cmd(args: Vec<&str>) -> Result<Vec<String>, String> {
    if args.is_empty() {
        return Err("missing body value".to_string());
    }
    Ok(args.into_iter().map(str::to_owned).collect())
}

fn parse_delay_cmd(args: Vec<&str>) -> Result<Vec<f64>, String> {
    if args.is_empty() {
        return Err("missing delay value".to_string());
    }
    Ok(args
        .into_iter()
        .map(|value| {
            let mut delay = value
                .parse::<f64>()
                .map_err(|_| "delay must be a number".to_string())?;

            if !delay.is_finite() || delay < 0.0 {
                return Err("delay must be a non-negative finite number".to_string());
            }
            delay = (delay * 10.0).round() / 10.0;

            Ok(delay)
        })
        .collect::<Result<Vec<f64>, String>>()?)
}
#[derive(Deserialize)]
#[serde(default)]
pub struct HttpCommand {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<String>,
    pub delay: Vec<f64>,
    pub stream: Option<String>,
    pub encoding: String,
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
        }
    }
}
pub fn parse_http_command(path: &str) -> Result<HttpCommand, String> {
    parse_command::<HttpCommand, _>(
        path,
        |mut result: HttpCommand, cmd: &str, args: Vec<&str>| {
            match cmd {
                "b" | "body" => result.body = parse_body_cmd(args)?,
                "c" | "code" => {
                    if let Some(&code) = args.first() {
                        let status = code
                            .parse::<u16>()
                            .map_err(|_| "HTTP status code must be an integer".to_string())?;

                        if !(200..=599).contains(&status) {
                            return Err("HTTP status code must be between 200 and 599".to_string());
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
                        return Err("header key and value cannot be empty".to_string());
                    }
                    result.headers.insert(k.to_string(), v.to_string());
                }
                "sse" => {
                    result.stream = Some("sse".to_string());
                }
                "stream" => {
                    result.stream = Some("stream".to_string());
                }
                _ => {}
            }
            Ok(result)
        },
    )
}
