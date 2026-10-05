use axum::Extension;
use axum::http::request::Parts;
use axum::{
    extract::{
        ConnectInfo, Request,
        ws::{Message, WebSocketUpgrade},
    },
    response::Response,
};
use humansize::{BINARY, format_size};
use json_patch::merge;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::{
    net::unix::SocketAddr,
    time::{Instant, sleep},
};

use crate::config::get_config;
use crate::middleware::IPInfo;
use crate::{handler, utils};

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
            let mut data = handler::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
            let _ = socket.send(Message::Text(data.to_string().into())).await;

            while let Some(Ok(message)) = socket.recv().await {
                started_at = Instant::now();
                let msg: serde_json::Value = match message {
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
                                "size": format!("{}",format_size(byte.len(), BINARY)),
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
                };
                data = handler::get_echo_data(&parts, &ip_info.ip, started_at.elapsed());
                merge(
                    &mut data,
                    &json!({
                        "message":msg,
                    }),
                );
                let _ = socket.send(Message::Text(data.to_string().into())).await;
            }
        })
}
