use crate::service::{WsCommand, parse_ws_command};
use futures_lite::StreamExt;
use serde_json::{Value, json};
use tokio::time::{Duration, Instant};

// 验证未指定响应体时，等待设定的延迟后只回显一次请求数据。
#[tokio::test]
async fn empty_body_yields_one_delayed_echo() {
    let data = json!({"duration": "1ms", "body": {"text": "/d:0.01"}});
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

// 验证两种脚本命令都要求提供脚本 ID。
#[tokio::test]
async fn requires_script_id() {
    for path in ["/s", "/script"] {
        assert_eq!(
            parse_ws_command(path).await.unwrap_err().to_string(),
            "missing script id"
        );
    }
}

// 验证脚本能读取当前消息，返回值替代静态响应体且只发送一次。
#[tokio::test]
async fn sends_script_result_as_one_frame() {
    crate::service::script::init_script();
    let mut command = WsCommand {
        script: "export default ({body}) => ({body})".into(),
        body: vec!["ignored".into()],
        ..Default::default()
    };
    let mut body = command
        .execute_script(json!({"body":{"text":"/s:123"}}))
        .await
        .unwrap();
    assert_eq!(
        body.next().await.unwrap().unwrap(),
        json!({"text":"/s:123"})
    );
    assert!(body.next().await.is_none());
}

// 验证生成器按顺序逐帧输出，抛出异常时报告错误并结束当前流。
#[tokio::test]
async fn streams_script_frames_until_error() {
    crate::service::script::init_script();
    let mut command = WsCommand {
        script: "export default () => ({ *body() { yield 1; yield 2; throw Error('failed'); } })"
            .into(),
        ..Default::default()
    };
    let mut body = command.execute_script(Value::Null).await.unwrap();
    for expected in [1, 2] {
        assert_eq!(body.next().await.unwrap().unwrap(), expected);
    }
    assert!(body.next().await.unwrap().is_err());
    assert!(body.next().await.is_none());
}
