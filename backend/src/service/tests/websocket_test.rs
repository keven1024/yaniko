use crate::service::HttpCommand;
use futures_lite::StreamExt;
use serde_json::{Value, json};
use tokio::time::{Duration, Instant};

// 验证脚本能读取当前消息，返回值替代静态响应体并按命令延迟发送一次。
#[tokio::test]
async fn sends_script_result_as_one_frame() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        script:
            "export default ({body}) => ({body, get delay() { throw Error('unexpected read') }})"
                .into(),
        body: vec!["ignored".into()],
        delay: vec![Duration::from_millis(10)],
        stream: Some("ws".into()),
        ..Default::default()
    };
    let mut body = command
        .execute_script(&json!({"body":{"text":"/s:123"}}))
        .await
        .unwrap();
    let start = Instant::now();
    assert_eq!(
        body.next().await.unwrap().unwrap(),
        json!({"text":"/s:123"})
    );
    assert!(start.elapsed() >= Duration::from_millis(10));
    assert!(body.next().await.is_none());
}

// 验证生成器按顺序逐帧输出，抛出异常时报告错误并结束当前流。
#[tokio::test]
async fn streams_script_frames_until_error() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        script: "export default () => ({ *body() { yield 1; yield 2; throw Error('failed'); } })"
            .into(),
        stream: Some("ws".into()),
        ..Default::default()
    };
    let mut body = command.execute_script(&Value::Null).await.unwrap();
    for expected in [1, 2] {
        assert_eq!(body.next().await.unwrap().unwrap(), expected);
    }
    assert!(body.next().await.unwrap().is_err());
    assert!(body.next().await.is_none());
}

// 异步生成器每次 yield 发送一帧，忽略命令延迟和响应元数据。
#[tokio::test]
async fn streams_async_body_without_metadata() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        delay: vec![Duration::from_secs(60)],
        script: "export default ({body}) => ({ status: 201, protocol: 'sse', delay: 60, async *body() { yield body; yield await Promise.resolve('done'); } })".into(),
        stream: Some("ws".into()),
        ..Default::default()
    };
    let mut frames = command.execute_script(&json!({"body": 42})).await.unwrap();
    assert_eq!(command.status, 200);
    assert_eq!(command.stream.as_deref(), Some("ws"));
    tokio::time::timeout(Duration::from_secs(1), async {
        assert_eq!(frames.next().await.unwrap().unwrap(), 42);
        assert_eq!(frames.next().await.unwrap().unwrap(), "done");
        assert!(frames.next().await.is_none());
    })
    .await
    .unwrap();
}

// WS 脚本共用响应解析，读取元数据时抛出的异常应返回错误。
#[tokio::test]
async fn reports_metadata_read_errors() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        script: "export default () => ({ get status() { throw 'HTTP only' }, body: 1 })".into(),
        stream: Some("ws".into()),
        ..Default::default()
    };
    assert!(command.execute_script(&Value::Null).await.is_err());
}

// 路径或脚本指定 WS 时，缺少 body 或值为 undefined 都应只发送一帧 null。
#[tokio::test]
async fn missing_script_body_yields_null() {
    crate::service::script::init_script();
    for (stream, script) in [
        (Some("ws"), "export default function* () { yield 1 }"),
        (Some("ws"), "export default () => ({text: 1})"),
        (Some("ws"), "export default () => ({body: undefined})"),
        (None, "export default () => ({protocol: 'ws'})"),
    ] {
        let mut command = HttpCommand {
            script: script.into(),
            stream: stream.map(String::from),
            ..Default::default()
        };
        let mut frames = command.execute_script(&Value::Null).await.unwrap();
        assert_eq!(frames.next().await.unwrap().unwrap(), Value::Null);
        assert!(frames.next().await.is_none());
    }
}
