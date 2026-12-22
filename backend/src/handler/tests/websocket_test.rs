use crate::{handler::handle_websocket, middleware::IPInfo};
use axum::{Extension, Router, routing::get};
use futures_util::{SinkExt, StreamExt};
use tokio::{
    net::TcpListener,
    time::{Duration, timeout},
};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Error, Message, error::ProtocolError, protocol::frame::coding::CloseCode},
};

// 验证立即断开、回放中断和回放结束后断开，只有 close 会发送正常关闭帧。
#[tokio::test]
async fn websocket_disconnects() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}/ws/", listener.local_addr().unwrap());
    let app = Router::new()
        .route("/ws/", get(handle_websocket))
        .layer(Extension(IPInfo { ip: String::new() }));
    let server = tokio::spawn(axum::serve(listener, app).into_future());

    for (path, reply, graceful) in [
        ("/a", false, false),
        ("/close", false, true),
        ("/b:first:second/d:0:2/abort:0.05", true, false),
        ("/b:first/c:0.05", true, true),
    ] {
        let (mut ws, _) = connect_async(&url).await.unwrap();
        assert!(ws.next().await.unwrap().unwrap().is_text());
        ws.send(Message::text(path)).await.unwrap();
        if reply {
            assert_eq!(
                ws.next().await.unwrap().unwrap(),
                Message::text(r#""first""#)
            );
        }
        let end = timeout(Duration::from_secs(1), ws.next())
            .await
            .unwrap()
            .unwrap();
        if graceful {
            assert!(
                matches!(end, Ok(Message::Close(Some(frame))) if frame.code == CloseCode::Normal)
            );
        } else {
            assert!(matches!(
                end,
                Err(Error::Protocol(ProtocolError::ResetWithoutClosingHandshake))
            ));
        }
    }
    server.abort();
}
