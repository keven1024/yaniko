use super::{
    BodyStream, parse_script_cmd,
    script::{ScriptResult, execute_script},
    to_body_stream,
};
use crate::utils::{self, CommandError};
use futures_lite::StreamExt;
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

impl WsCommand {
    pub fn build_body_stream(self, data: Value) -> BodyStream<Value> {
        if !self.script.is_empty() {
            return Box::pin(async_stream::try_stream! {
                let mut frames = match execute_script::<Value, Value>(self.script, data)
                    .await.map_err(std::io::Error::other)? {
                    ScriptResult::Value(value) => to_body_stream(vec![value], self.delay),
                    ScriptResult::Stream(frames) => frames,
                };
                while let Some(frame) = frames.next().await {
                    yield frame?;
                }
            });
        }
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
