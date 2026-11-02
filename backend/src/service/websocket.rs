use crate::utils::{self, CommandError};
use serde::Deserialize;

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
    utils::parse_command::<WsCommand, _, _>(
        path,
        |mut result: WsCommand, cmd: String, args: Vec<String>| async move {
            match cmd.as_str() {
                "b" | "body" => result.body = utils::parse_body_cmd(args)?,
                "d" | "delay" => result.delay = utils::parse_delay_cmd(args)?,
                _ => {}
            };
            Ok(result)
        },
    )
    .await
}
