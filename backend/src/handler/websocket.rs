use axum::Extension;
use axum::{
    extract::{
        Request,
        ws::{Message, WebSocketUpgrade},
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

pub async fn handle_websocket(
    ws: WebSocketUpgrade,
    Extension(ip_info): Extension<IPInfo>,
    req: Request,
) -> Response {
    let mut started_at = Instant::now();
    let cfg = get_config();
    ws.max_message_size(cfg.max_body_size)
        .on_upgrade(move |mut socket| async move {
            let (parts, _) = req.into_parts();
            let data = service::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
            let _ = socket.send(Message::Text(data.to_string().into())).await;

            while let Some(Ok(message)) = socket.recv().await {
                started_at = Instant::now();
                let msg = parse_message(message);
                let command: WsCommand = match (msg.get("type"), msg.get("text")) {
                    (Some(Value::String(t)), Some(Value::String(v))) => {
                        if t != "text" {
                            continue;
                        }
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

                let mut data = service::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
                data["message"] = msg;
                let mut body = command.build_body_stream(data);
                while let Some(Ok(chunk)) = body.next().await {
                    if socket
                        .send(Message::Text(chunk.to_string().into()))
                        .await
                        .is_err()
                    {
                        return;
                    }
                }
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
