use crate::service::{WsCommand, parse_ws_command};
use futures_lite::StreamExt;
use serde_json::{Value, json};
use tokio::time::{Duration, Instant};

// 验证未指定响应体时，等待设定的延迟后只回显一次请求数据。
#[tokio::test]
async fn empty_body_yields_one_delayed_echo() {
    let data = json!({"duration": "1ms", "message": {"text": "/d:0.01"}});
    let mut body = WsCommand {
        delay: vec![Duration::from_millis(10)],
        ..Default::default()
    }
    .build_body_stream(data.clone());
    let start = Instant::now();
    assert_eq!(body.next().await.unwrap().unwrap(), data);
    assert!(start.elapsed() >= Duration::from_millis(10));
    assert!(body.next().await.is_none());
}

// 验证响应帧按顺序输出，且两帧之间的间隔至少为 10 毫秒。
#[tokio::test]
async fn sends_chunks_in_order_with_delay_between_frames() {
    let mut body = WsCommand {
        body: vec!["first".into(), "second".into()],
        delay: vec![Duration::ZERO, Duration::from_millis(10)],
        ..Default::default()
    }
    .build_body_stream(Value::Null);
    assert_eq!(body.next().await.unwrap().unwrap(), "first");
    let start = Instant::now();
    assert_eq!(body.next().await.unwrap().unwrap(), "second");
    assert!(start.elapsed() >= Duration::from_millis(10));
    assert!(body.next().await.is_none());
}

// 验证两种断开命令支持立即执行和小数秒，并拒绝无效时长或多个参数。
#[tokio::test]
async fn parses_disconnect_commands() {
    let cmd = parse_ws_command("/a/close:0.025").await.unwrap();
    assert_eq!(cmd.abort, Some(Duration::ZERO));
    assert_eq!(cmd.close, Some(Duration::from_millis(25)));
    let cmd = parse_ws_command("/abort:120/c").await.unwrap();
    assert_eq!(cmd.abort, Some(Duration::from_secs(120)));
    assert_eq!(cmd.close, Some(Duration::ZERO));
    for path in ["/a:-1", "/close:121", "/abort:NaN", "/c:1:2"] {
        assert!(parse_ws_command(path).await.is_err());
    }
}
