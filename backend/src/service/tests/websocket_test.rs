use crate::service::{HttpCommand, parse_http_command};
use futures_lite::StreamExt;
use serde_json::{Value, json};
use tokio::time::{Duration, Instant};

// 验证未指定响应体时，按字段拆分请求数据并逐帧延迟回显。
#[tokio::test]
async fn empty_body_echoes_each_field() {
    let data = json!({"duration": "1ms", "body": {"text": "/d:0.01"}});
    let mut body = HttpCommand {
        delay: vec![Duration::from_millis(10)],
        stream: Some("ws".into()),
        ..Default::default()
    }
    .build_body_stream(&data);
    let start = Instant::now();
    for (key, value) in data.as_object().unwrap() {
        assert_eq!(body.next().await.unwrap().unwrap(), json!({(key): value}));
    }
    assert!(start.elapsed() >= Duration::from_millis(10));
    assert!(body.next().await.is_none());
}

// 验证响应帧按顺序输出，且两帧之间的间隔至少为 10 毫秒。
#[tokio::test]
async fn sends_chunks_in_order_with_delay_between_frames() {
    let mut body = HttpCommand {
        body: vec!["first".into(), "second".into()],
        delay: vec![Duration::ZERO, Duration::from_millis(10)],
        stream: Some("ws".into()),
        ..Default::default()
    }
    .build_body_stream(&Value::Null);
    assert_eq!(body.next().await.unwrap().unwrap(), "first");
    let start = Instant::now();
    assert_eq!(body.next().await.unwrap().unwrap(), "second");
    assert!(start.elapsed() >= Duration::from_millis(10));
    assert!(body.next().await.is_none());
}

// WS 路径共用状态码和 abort 参数校验，旧的 close 命令不生效。
#[tokio::test]
async fn parses_ws_path_commands() {
    let cmd = parse_http_command("/ws/a/close:0.025/c:201").await.unwrap();
    assert_eq!(cmd.status, 201);
    assert_eq!(cmd.abort, Some(Duration::ZERO));
    assert_eq!(cmd.stream.as_deref(), Some("ws"));
    assert_eq!(
        parse_http_command("/abort:120").await.unwrap().abort,
        Some(Duration::from_secs(120))
    );
    for path in ["/a:-1", "/abort:121", "/abort:NaN", "/a:1:2"] {
        assert!(parse_http_command(path).await.is_err());
    }
}

// 验证两种脚本命令都要求提供脚本 ID。
#[tokio::test]
async fn requires_script_id() {
    for path in ["/s", "/script"] {
        assert_eq!(
            parse_http_command(path).await.unwrap_err().to_string(),
            "missing script id"
        );
    }
}

// 验证脚本能读取当前消息，返回值替代静态响应体且只发送一次。
#[tokio::test]
async fn sends_script_result_as_one_frame() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        script: "export default ({body}) => ({body})".into(),
        body: vec!["ignored".into()],
        stream: Some("ws".into()),
        ..Default::default()
    };
    let mut body = command
        .execute_script(&json!({"body":{"text":"/s:123"}}))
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

// 异步生成器每次 yield 发送一帧，响应元数据不应出现在消息中。
#[tokio::test]
async fn streams_async_body_without_metadata() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        script: "export default ({body}) => ({ status: 201, protocol: 'sse', async *body() { yield body; yield await Promise.resolve('done'); } })".into(),
        stream: Some("ws".into()),
        ..Default::default()
    };
    let mut frames = command.execute_script(&json!({"body": 42})).await.unwrap();
    assert_eq!(command.status, 200);
    assert_eq!(command.stream.as_deref(), Some("ws"));
    assert_eq!(frames.next().await.unwrap().unwrap(), 42);
    assert_eq!(frames.next().await.unwrap().unwrap(), "done");
    assert!(frames.next().await.is_none());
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

// 普通帧使用命令延迟，不读取脚本返回的 delay。
#[tokio::test]
async fn script_frame_keeps_command_delay() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        script: "export default () => ({body: 1, get delay() { throw Error('unexpected read') }})"
            .into(),
        delay: vec![Duration::from_millis(10)],
        stream: Some("ws".into()),
        ..Default::default()
    };
    let mut frames = command.execute_script(&Value::Null).await.unwrap();
    let start = Instant::now();
    assert_eq!(frames.next().await.unwrap().unwrap(), 1);
    assert!(start.elapsed() >= Duration::from_millis(10));
}

// 生成器自行控制帧间隔，命令和脚本的 delay 均不应阻塞发送。
#[tokio::test]
async fn generator_ignores_delay() {
    crate::service::script::init_script();
    for field in ["", "delay: 60,"] {
        let mut command = HttpCommand {
            script: format!("export default () => ({{{field} *body() {{ yield 1; yield 2 }} }})"),
            delay: vec![Duration::from_secs(60)],
            stream: Some("ws".into()),
            ..Default::default()
        };
        let mut frames = command.execute_script(&Value::Null).await.unwrap();
        for expected in [1, 2] {
            assert_eq!(
                tokio::time::timeout(Duration::from_secs(1), frames.next())
                    .await
                    .unwrap()
                    .unwrap()
                    .unwrap(),
                expected
            );
        }
    }
}

// 异步生成器可通过 sleep 控制两帧之间的等待时间。
#[tokio::test]
async fn script_controls_frame_interval() {
    crate::service::script::init_script();
    let mut command = HttpCommand {
        script: "export default () => ({async *body() { yield 1; await sleep(20); yield 2 }})"
            .into(),
        stream: Some("ws".into()),
        ..Default::default()
    };
    let mut frames = command.execute_script(&Value::Null).await.unwrap();
    assert_eq!(frames.next().await.unwrap().unwrap(), 1);
    let start = Instant::now();
    assert_eq!(frames.next().await.unwrap().unwrap(), 2);
    assert!(start.elapsed() >= Duration::from_millis(15));
}
