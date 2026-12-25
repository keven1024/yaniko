use axum::{
    extract::{
        FromRequestParts,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::request::Parts,
    response::{IntoResponse, Response},
};
use futures_lite::StreamExt;
use humansize::{BINARY, format_size};
use serde_json::{Value, json};
use std::{
    ops::ControlFlow::{Break, Continue},
    sync::Arc,
};
use tokio::time::Instant;

use crate::{
    config::get_config,
    domain::{request_interaction::Direction, request_log::Outcome},
    service::{BodyStream, LogEvent, RequestGuard, get_body_chunks, parse_http_command},
    utils,
};

pub async fn ws_response(
    parts: &mut Parts,
    mut body: BodyStream<Value>,
    mut data: Value,
    guard: Arc<RequestGuard>,
    mut deadline: Option<Instant>,
) -> Result<Response, Response> {
    let ws = WebSocketUpgrade::from_request_parts(parts, &())
        .await
        .map_err(IntoResponse::into_response)?;
    let shutdown = utils::get_shutdown();
    // 在 Axum 派发升级任务前登记，避免停机漏等尚未执行的回调。
    let task = shutdown.tasks.token();
    Ok(ws
        .max_message_size(get_config().max_body_size)
        .on_upgrade(move |mut socket| async move {
            let mut index = 0;
            let outcome = loop {
                let cutoff = deadline;
                let next = async {
                    let message = tokio::select! {
                        message = socket.recv() => match message.transpose()? {
                            Some(Message::Close(_)) | None => return Ok(Break(Outcome::Completed)),
                            Some(Message::Ping(_) | Message::Pong(_)) => return Ok(Continue(())),
                            Some(message) => message,
                        },
                        chunk = body.next() => {
                            if let Some(chunk) = chunk {
                                let value = chunk.unwrap_or_else(|e| json!({"error": e.to_string()}));
                                send_frame(&mut socket, &guard, &mut index, value).await?;
                            } else {
                                body = Box::pin(futures_lite::stream::pending());
                            }
                            return Ok(Continue(()));
                        }
                    };
                    let started_at = Instant::now();
                    let msg = parse_message(message);
                    guard.upsert_log_event(LogEvent::interaction(Direction::Inbound, index, msg.clone())).await;
                    index += 1;
                    let Ok(mut command) = parse_http_command(msg["text"].as_str().unwrap_or_default()).await else {
                        send_frame(&mut socket, &guard, &mut index, json!({"error":"parse command fail"})).await?;
                        return Ok(Continue(()));
                    };
                    // 单独的 abort 只设置断开时间，不替换当前流。
                    if let Some(delay) = command.abort {
                        let at = started_at + delay;
                        deadline = Some(deadline.map_or(at, |old| old.min(at)));
                    }
                    // 覆盖 parse_http_command 的默认设置
                    command.stream = Some("ws".into());

                    data["duration"] = utils::format_duration(started_at.elapsed()).into();
                    data["body"] = msg;
                    if !command.script.is_empty() {
                        let input = data.clone();
                        body = Box::pin(async_stream::try_stream! {
                            let mut frames = command.execute_script(&input).await.map_err(std::io::Error::other)?;
                            while let Some(frame) = frames.next().await {
                                yield frame?;
                            }
                        });
                    } else if !command.body.is_empty() || !command.delay.is_empty() {
                        body = command.build_body_stream(&data);
                    } else if command.abort.is_none() {
                        // 普通消息独立回显，保留正在等待下一帧的流。
                        for value in get_body_chunks(&command.body, &data) {
                            send_frame(&mut socket, &guard, &mut index, value).await?;
                        }
                    }
                    Ok::<_, axum::Error>(Continue(()))
                };
                let result = tokio::select! {
                    biased;
                    _ = shutdown.token.cancelled() => break Outcome::Aborted,
                    _ = async {
                        if let Some(at) = cutoff {
                            tokio::time::sleep_until(at).await;
                        }
                    }, if cutoff.is_some() => break Outcome::Aborted,
                    result = next, if cutoff.is_none_or(|at| Instant::now() < at) => result,
                };
                match result {
                    Ok(Continue(())) => continue,
                    Ok(Break(outcome)) => break outcome,
                    Err(_) => break Outcome::Aborted,
                }
            };
            guard.upsert_log_event(LogEvent::Update(outcome.into())).await;
            drop(task);
        }))
}

async fn send_frame(
    socket: &mut WebSocket,
    guard: &RequestGuard,
    index: &mut usize,
    value: Value,
) -> Result<(), axum::Error> {
    socket.send(Message::Text(value.to_string().into())).await?;
    guard
        .upsert_log_event(LogEvent::interaction(Direction::Outbound, *index, value))
        .await;
    *index += 1;
    Ok(())
}

fn parse_message(message: Message) -> Value {
    match message {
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
        Message::Ping(_) | Message::Pong(_) | Message::Close(_) => Value::Null,
        Message::Text(text) => {
            json!({
                "type":"text",
                "text":text.to_string()
            })
        }
    }
}
