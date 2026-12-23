use super::{
    BodyStream,
    body::resolve_body,
    parse_script_cmd,
    script::{execute_script, generator_stream},
    to_body_stream,
};
use crate::utils::{self, CommandError, ScriptRuntime};
use boa_engine::{JsValue, value::TryFromJs};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

#[derive(Deserialize, Debug)]
#[serde(default)]
#[derive(Default)]
pub struct WsCommand {
    pub abort: Option<Duration>,
    pub close: Option<Duration>,
    pub script: String,
    pub body: Vec<String>,
    pub delay: Vec<Duration>,
}

struct WsScriptResponse {
    body: BodyStream<Value>,
    metadata: WsScriptMetaData,
}

#[derive(TryFromJs)]
struct WsScriptMetaData {}

async fn parse_ws_response(
    mut runtime: ScriptRuntime,
    value: JsValue,
    delay: Vec<Duration>,
) -> Result<WsScriptResponse, Box<dyn std::error::Error>> {
    let object = value.as_object().ok_or("expected JavaScript object")?;
    let body = resolve_body(&mut runtime, object).await?;
    let metadata = value.try_js_into(&mut runtime.context)?;
    let body = match runtime.try_generator(&body) {
        Ok(generator) => generator_stream(generator),
        Err(mut runtime) => to_body_stream(
            vec![
                body.to_json(&mut runtime.context)?
                    .ok_or("missing field `body`")?,
            ],
            delay,
        ),
    };
    Ok(WsScriptResponse { body, metadata })
}

impl WsCommand {
    pub async fn execute_script(&mut self, data: Value) -> Result<BodyStream<Value>, CommandError> {
        let delay = std::mem::take(&mut self.delay);
        let WsScriptResponse {
            body,
            metadata: _metadata,
        } = execute_script(
            std::mem::take(&mut self.script),
            data,
            async move |runtime, value| parse_ws_response(runtime, value, delay).await,
        )
        .await?;
        Ok(body)
    }

    pub fn build_body_stream(self, data: Value) -> BodyStream<Value> {
        let chunks = if self.body.is_empty() {
            vec![data]
        } else {
            self.body.into_iter().map(Value::String).collect()
        };
        to_body_stream(chunks, self.delay)
    }
}

pub async fn parse_ws_command(path: &str) -> Result<WsCommand, CommandError> {
    utils::parse_command::<WsCommand, _, _>(
        path,
        |mut result: WsCommand, cmd: String, args: Vec<String>| async move {
            match cmd.as_str() {
                "a" | "abort" => result.abort = Some(utils::parse_timeout_cmd("abort", args)?),
                "c" | "close" => result.close = Some(utils::parse_timeout_cmd("close", args)?),
                "b" | "body" => result.body = utils::parse_body_cmd(args)?,
                "d" | "delay" => result.delay = utils::parse_duration_cmd(args)?,
                "s" | "script" => result.script = parse_script_cmd(&args).await?,
                _ => {}
            };
            Ok(result)
        },
    )
    .await
}
