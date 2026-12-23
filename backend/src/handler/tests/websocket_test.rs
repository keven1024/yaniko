use crate::{
    middleware::{IPInfo, cookie::UserInfo},
    route::with_router,
};
use axum::{Extension, Router};
use futures_util::{SinkExt, StreamExt};
use tokio::{
    net::TcpListener,
    time::{Duration, timeout},
};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Error, Message, error::ProtocolError},
};

async fn serve_ws() -> (String, tokio::task::JoinHandle<std::io::Result<()>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}/ws", listener.local_addr().unwrap());
    let app = with_router(Router::new())
        .layer(Extension(UserInfo {
            session_id: String::new(),
        }))
        .layer(Extension(IPInfo { ip: String::new() }));
    (url, tokio::spawn(axum::serve(listener, app).into_future()))
}

async fn expect_text(
    ws: &mut (impl futures_util::Stream<Item = Result<Message, Error>> + Unpin),
    expected: &str,
) {
    assert_eq!(
        timeout(Duration::from_secs(1), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap(),
        Message::text(expected.to_owned())
    );
}

// WS 消息校验 HTTP 参数，错误后仍能在同一连接按顺序接收多帧。
#[tokio::test]
async fn websocket_streams_url_and_message_commands() {
    let (url, server) = serve_ws().await;
    let (mut ws, _) = connect_async(format!("{url}/b:first:second"))
        .await
        .unwrap();
    expect_text(&mut ws, r#""first""#).await;
    expect_text(&mut ws, r#""second""#).await;
    ws.send(Message::text("/c:999")).await.unwrap();
    expect_text(&mut ws, r#"{"error":"parse command fail"}"#).await;
    ws.send(Message::text("/close/c:201/b:third:fourth"))
        .await
        .unwrap();
    expect_text(&mut ws, r#""third""#).await;
    expect_text(&mut ws, r#""fourth""#).await;
    ws.close(None).await.unwrap();
    server.abort();
}

// 验证 URL 和消息中的 abort 能立即断开、打断回放或在等待下一条消息时断开。
#[tokio::test]
async fn websocket_disconnects() {
    let (url, server) = serve_ws().await;
    for (path, command, reply) in [
        ("/a", None, false),
        ("/b:ready", Some("/a"), false),
        ("/b:ready", Some("/b:first:second/d:0:2/abort:0.05"), true),
        ("/b:ready", Some("/b:first/a:0.05"), true),
    ] {
        let (mut ws, _) = connect_async(format!("{url}{path}")).await.unwrap();
        if let Some(command) = command {
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::text(r#""ready""#)
            );
            ws.send(Message::text(command)).await.unwrap();
        }
        if reply {
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::text(r#""first""#)
            );
        }
        assert!(matches!(
            timeout(Duration::from_secs(1), ws.next())
                .await
                .unwrap()
                .unwrap(),
            Err(Error::Protocol(ProtocolError::ResetWithoutClosingHandshake))
        ));
    }
    server.abort();
}

// 未指定 body 时，握手和后续文本消息都按顶层字段逐帧回显。
#[tokio::test]
async fn websocket_echoes_fields() {
    let (url, server) = serve_ws().await;
    let (mut ws, _) = connect_async(format!("{url}/")).await.unwrap();
    ws.send(Message::text("hello")).await.unwrap();
    let mut paths = 0;
    let mut messages = 0;
    loop {
        let frame = timeout(Duration::from_secs(1), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let value: serde_json::Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 1);
        paths += usize::from(value["path"] == "/ws/");
        messages += usize::from(value["body"]["text"] == "hello");
        if paths == 2 && messages == 1 {
            break;
        }
    }
    ws.close(None).await.unwrap();
    server.abort();
}

// 延迟断开不覆盖旧流，普通消息和心跳也不应中断回放或推迟截止时间。
#[tokio::test]
async fn delayed_abort_keeps_current_stream() {
    let (url, server) = serve_ws().await;
    let (mut ws, _) = connect_async(format!("{url}/b:start:next:late/d:0:0.2:3"))
        .await
        .unwrap();
    expect_text(&mut ws, r#""start""#).await;
    let started = tokio::time::Instant::now();
    ws.send(Message::text("/abort:0.5")).await.unwrap();
    ws.send(Message::text("/abort:5")).await.unwrap();
    ws.send(Message::Pong(Default::default())).await.unwrap();
    ws.send(Message::text("hello")).await.unwrap();
    let mut echoed = false;
    let mut continued = false;
    loop {
        match timeout(Duration::from_secs(1), ws.next())
            .await
            .unwrap()
            .unwrap()
        {
            Ok(Message::Text(text)) => {
                let value: serde_json::Value = serde_json::from_str(&text).unwrap();
                assert_ne!(value, "late");
                if let Some(body) = value.get("body") {
                    assert_eq!(body["text"], "hello");
                    echoed = true;
                }
                continued |= value == "next";
            }
            Err(Error::Protocol(ProtocolError::ResetWithoutClosingHandshake)) => break,
            other => panic!("unexpected frame: {other:?}"),
        }
    }
    assert!(echoed && continued);
    assert!(started.elapsed() >= Duration::from_millis(500));
    server.abort();
}

// 新 body 命令立即替换等待中的旧流，原来的断开时间仍然有效。
#[tokio::test]
async fn new_body_replaces_pending_stream() {
    let (url, server) = serve_ws().await;
    let (mut ws, _) = connect_async(format!("{url}/b:start:old/d:0:0.25"))
        .await
        .unwrap();
    expect_text(&mut ws, r#""start""#).await;
    ws.send(Message::text("/abort:0.5")).await.unwrap();
    ws.send(Message::text("/b:new")).await.unwrap();
    expect_text(&mut ws, r#""new""#).await;
    assert!(matches!(
        timeout(Duration::from_secs(1), ws.next())
            .await
            .unwrap()
            .unwrap(),
        Err(Error::Protocol(ProtocolError::ResetWithoutClosingHandshake))
    ));
    server.abort();
}
