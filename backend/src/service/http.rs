use super::{
    BodyStream,
    body::resolve_body,
    get_body_chunks, parse_script_cmd,
    script::{execute_script, generator_stream},
    to_body_stream,
};
use crate::domain::request_log::Protocol;
use crate::utils::{self, CommandError, ScriptRuntime};
use axum::http::header::CONTENT_ENCODING;
use boa_engine::{JsValue, value::TryFromJs};
use rand::prelude::IndexedRandom;
use serde_json::Value;
use std::{collections::HashMap, error::Error, time::Duration};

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

    pub async fn execute_script(
        &mut self,
        data: &Value,
    ) -> Result<BodyStream<Value>, CommandError> {
        let ws = self.stream.as_deref() == Some("ws");
        let delay = std::mem::take(&mut self.delay);
        let HttpScriptResponse { body, metadata } = execute_script(
            std::mem::take(&mut self.script),
            data.clone(),
            async move |runtime, value| parse_http_response(runtime, value, delay).await,
        )
        .await?;
        if ws {
            return Ok(body);
        }
        if let Some(protocol) = metadata.protocol {
            self.stream = match protocol.as_str() {
                "http" => None,
                "sse" | "stream" | "ws" => Some(protocol),
                _ => return Err("protocol must be http, sse, stream or ws".into()),
            };
        }

        if let Some(status @ 200..=599) = metadata.status {
            self.status = status;
        }
        if let Some(headers) = metadata.headers.filter(|headers| !headers.is_empty()) {
            self.headers = headers;
        }
        if let Some(encoding) = metadata.encoding {
            self.encoding = parse_encoding(&encoding)?;
        }
        self.headers
            .insert(CONTENT_ENCODING.to_string(), self.encoding.clone());
        Ok(body)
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

pub fn parse_protocol(command: &HttpCommand, body: &Value) -> Protocol {
    match command.stream.as_deref() {
        Some("ws") => Protocol::WebSocket,
        _ if body["type"] == "grpc" => Protocol::Grpc,
        Some("sse") => Protocol::Sse,
        _ => Protocol::Http,
    }
}

pub async fn parse_http_command(path: &str) -> Result<HttpCommand, CommandError> {
    utils::parse_command::<HttpCommand, _, _>(
        path,
        |mut result: HttpCommand, cmd: String, args: Vec<String>| async move {
            match cmd.as_str() {
                "a" | "abort" => result.abort = Some(utils::parse_timeout_cmd("abort", args)?),
                "b" | "body" => result.body = utils::parse_body_cmd(args)?,
                "d" | "delay" => result.delay = utils::parse_duration_cmd(args)?,
                "s" | "script" => result.script = parse_script_cmd(&args).await?,
                "c" | "code" => {
                    if let Some(code) = args.first() {
                        let status = code.parse::<u16>()?;

                        if !(200..=599).contains(&status) {
                            return Err("HTTP status code must be between 200 and 599".into());
                        }
                        result.status = status
                    }
                }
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
                "sse" | "stream" | "ws" => result.stream = Some(cmd),
                _ => {}
            }
            Ok(result)
        },
    )
    .await
}

struct HttpScriptResponse {
    body: BodyStream<Value>,
    metadata: HttpScriptMetaData,
}

#[derive(TryFromJs)]
struct HttpScriptMetaData {
    protocol: Option<String>,
    status: Option<u16>,
    headers: Option<HashMap<String, String>>,
    encoding: Option<String>,
}

async fn parse_http_response(
    mut runtime: ScriptRuntime,
    value: JsValue,
    delay: Vec<Duration>,
) -> Result<HttpScriptResponse, Box<dyn Error>> {
    let object = value.as_object().ok_or("expected JavaScript object")?;
    let body = resolve_body(&mut runtime, object).await?;
    let metadata: HttpScriptMetaData = value.try_js_into(&mut runtime.context)?;
    let body = match runtime.try_generator(&body) {
        Ok(_) if metadata.protocol.as_deref() == Some("http") => {
            return Err("protocol http cannot use a generator body".into());
        }
        Ok(generator) => generator_stream(generator),
        Err(mut runtime) => to_body_stream(
            vec![body.to_json(&mut runtime.context)?.unwrap_or_default()],
            delay,
        ),
    };
    Ok(HttpScriptResponse { body, metadata })
}
