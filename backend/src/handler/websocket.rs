use axum::Extension;
use axum::{
    extract::{
        Request,
        ws::{CloseFrame, Message, WebSocketUpgrade, close_code},
    },
    response::Response,
};
use futures_lite::StreamExt;
use humansize::{BINARY, format_size};
use serde_json::{Value, json};
use tokio::time::Instant;

use crate::config::get_config;
use crate::middleware::IPInfo;
use crate::service::{WsCommand, parse_ws_command};
use crate::{service, utils};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Disconnect {
    Abort,
    Close,
}

pub async fn handle_websocket(
    ws: WebSocketUpgrade,
    Extension(ip_info): Extension<IPInfo>,
    req: Request,
) -> Response {
    let conn_started_at = Instant::now();
    let cfg = get_config();
    ws.max_message_size(cfg.max_body_size)
        .on_upgrade(move |mut socket| async move {
            let (parts, _) = req.into_parts();
            let echo = service::get_echo_data(&parts, &ip_info.ip, conn_started_at.elapsed());
            let mut command = WsCommand::default();
            let mut data = echo.clone();
            let mut disconnect = None;
            loop {
                let get_async_next_message = async {
                    let mut body = if command.script.is_empty() {
                        command.build_body_stream(data)
                    } else {
                        command.execute_script(data).await.unwrap_or_else(|error| {
                            Box::pin(futures_lite::stream::once(Err(std::io::Error::other(
                                error,
                            ))))
                        })
                    };
                    while let Some(chunk) = body.next().await {
                        let chunk = chunk.unwrap_or_else(|e| json!({"error": e.to_string()}));
                        socket
                            .send(Message::Text(chunk.to_string().into()))
                            .await
                            .ok()?;
                    }
                    socket.recv().await?.ok()
                };
                let message = match disconnect {
                    Some((deadline, action)) => tokio::select! {
                        biased;
                        _ = tokio::time::sleep_until(deadline) => {
                            if action == Disconnect::Close {
                                let _ = socket.send(Message::Close(Some(CloseFrame {
                                    code: close_code::NORMAL,
                                    reason: "".into(),
                                }))).await;
                            }
                            return;
                        }
                        msg = get_async_next_message, if Instant::now() < deadline => msg,
                    },
                    None => get_async_next_message.await,
                };
                let Some(message) = message else { return };
                let msg_started_at = Instant::now();
                let msg = parse_message(message);
                command = match msg.get("text") {
                    Some(Value::String(v)) => {
                        if let Ok(cmd) = parse_ws_command(v).await {
                            cmd
                        } else {
                            let _ = socket
                                .send(Message::Text(
                                    json!({
                                        "error":"parse command fail"
                                    })
                                    .to_string()
                                    .into(),
                                ))
                                .await;
                            WsCommand::default()
                        }
                    }
                    _ => WsCommand::default(),
                };

                data = echo.clone();
                data["duration"] = utils::format_duration(msg_started_at.elapsed()).into();
                data["body"] = msg;
                // 计时跨消息生效，最早的截止时间优先，同一时刻优先异常断开。
                disconnect = [
                    disconnect,
                    command
                        .abort
                        .map(|d| (msg_started_at + d, Disconnect::Abort)),
                    command
                        .close
                        .map(|d| (msg_started_at + d, Disconnect::Close)),
                ]
                .into_iter()
                .flatten()
                .min();
            }
        })
}

fn parse_message(message: Message) -> serde_json::Value {
    match message {
        Message::Ping(_) => {
            json!({
                "type":"ping",
            })
        }
        Message::Pong(_) => {
            json!({
                "type":"pong",
            })
        }
        Message::Close(_) => {
            json!({
                "type":"close",
            })
        }
        Message::Binary(byte) => {
            if let Ok(mime) = utils::get_mime_form_byte(&byte) {
                json!({
                    "type":"binary",
                    "mime_type":mime.mime_type,
                    "size": format_size(byte.len(), BINARY).to_string(),
                    "ext":mime.ext
                })
            } else {
                json!(Value::Null)
            }
        }
        Message::Text(text) => {
            json!({
                "type":"text",
                "text":text.to_string()
            })
        }
    }
}
