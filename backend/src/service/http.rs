use super::{
    BodyStream,
    body::resolve_body,
    get_body_chunks, parse_script_cmd,
    script::{execute_script, generator_stream},
    to_body_stream,
};
use crate::utils::{self, CommandError, ScriptRuntime};
use axum::http::header::CONTENT_ENCODING;
use boa_engine::{JsValue, property::PropertyKey};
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
        let delay = std::mem::take(&mut self.delay);
        let result = execute_script(
            std::mem::take(&mut self.script),
            data.clone(),
            async move |runtime, value| parse_http_response(runtime, value, delay).await,
        )
        .await?;
        if let Some(protocol) = result.protocol {
            self.stream = match protocol.as_str() {
                "http" => None,
                "sse" | "stream" => Some(protocol),
                _ => return Err("protocol must be http, sse or stream".into()),
            };
        }

        if let Some(status @ 200..=599) = result.status {
            self.status = status;
        }
        if !result.headers.is_empty() {
            self.headers = result.headers;
        }
        if let Some(encoding) = result.encoding {
            self.encoding = parse_encoding(&encoding)?;
        }
        self.headers
            .insert(CONTENT_ENCODING.to_string(), self.encoding.clone());
        Ok(result.body)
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
                "a" | "abort" => result.abort = Some(utils::parse_timeout_cmd("abort", args)?),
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
                "s" | "script" => result.script = parse_script_cmd(&args).await?,
                _ => {}
            }
            Ok(result)
        },
    )
    .await
}

struct ScriptHttpResponse {
    body: BodyStream<Value>,
    protocol: Option<String>,
    status: Option<u16>,
    headers: HashMap<String, String>,
    encoding: Option<String>,
}

async fn parse_http_response(
    mut runtime: ScriptRuntime,
    value: JsValue,
    delay: Vec<Duration>,
) -> Result<ScriptHttpResponse, Box<dyn Error>> {
    let object = value.as_object().ok_or("expected JavaScript object")?;
    let body = resolve_body(&mut runtime, object.clone()).await?;
    let mut result = runtime.try_generator(&body);
    let context = match &mut result {
        Ok(generator) => generator.context_mut(),
        Err(runtime) => &mut runtime.context,
    };

    let mut response = serde_json::json!({"headers": {}});
    for key in object.own_property_keys(context)? {
        if let PropertyKey::String(key) = key
            && key != "body"
            && let Some(json) = object.get(key.clone(), context)?.to_json(context)?
        {
            response[key.to_std_string()?] = json;
        }
    }
    let protocol: Option<String> = serde_json::from_value(response["protocol"].take())?;
    let body = match result {
        Ok(_) if protocol.as_deref() == Some("http") => {
            return Err("protocol http cannot use a generator body".into());
        }
        Ok(generator) => generator_stream(generator),
        Err(mut runtime) => to_body_stream(
            vec![body.to_json(&mut runtime.context)?.unwrap_or_default()],
            delay,
        ),
    };
    Ok(ScriptHttpResponse {
        body,
        protocol,
        status: serde_json::from_value(response["status"].take())?,
        headers: serde_json::from_value(response["headers"].take())?,
        encoding: serde_json::from_value(response["encoding"].take())?,
    })
}
