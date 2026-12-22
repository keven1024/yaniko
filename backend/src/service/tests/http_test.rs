use crate::service::{BodyStream, execute_script_http_command, parse_http_command};
use serde_json::Value;

// 验证简写和全写命令都能解析状态码、响应头、响应体和延迟。
#[tokio::test]
async fn happy_path() {
    for path in [
        "/c:201/h:content-type:application-json/test/h:x-key:value/b:hello/d:1",
        "/code:201/header:content-type:application-json/header:x-key:value/body:hello/delay:2",
    ] {
        let command = parse_http_command(path).await.unwrap();
        assert_eq!(command.status, 201);
        assert_eq!(command.headers.len(), 2);
        assert_eq!(command.headers["content-type"], "application-json");
        assert_eq!(command.headers["x-key"], "value");
        assert_eq!(command.body, vec!["hello".to_string()]);
        assert!(command.delay.iter().any(|value| !value.is_zero()));
    }
}

// 验证响应头中的转义冒号、斜杠和反斜杠能正确还原。
#[tokio::test]
async fn handles_escaped_delimiters_and_backslashes() {
    let command = parse_http_command(r"/h:x\:key:https\:\/\/example.com/h:key:value\\/c:201")
        .await
        .unwrap();
    assert_eq!(command.status, 201);
    assert_eq!(command.headers.len(), 2);
    assert_eq!(command.headers[r"x:key"], r"https://example.com");
    assert_eq!(command.headers["key"], r"value\");
}

// 验证 JSON 数组和对象在解析后仍保留为完整的响应体字符串。
#[tokio::test]
async fn parses_json_bodies() {
    let array_command = parse_http_command(r"/b:[1,2]").await.unwrap();
    assert_eq!(array_command.body, vec!["[1,2]".to_string()]);

    let object_command = parse_http_command(r#"/b:{"a"\:1}"#).await.unwrap();

    assert_eq!(object_command.body, vec![r#"{"a":1}"#.to_string()]);
}

// 验证普通响应只返回一个候选响应体，未指定响应体时返回空流，供处理层回显请求。
// 验证未指定响应体时，stream 和 SSE 会按字段分块输出请求数据。
#[tokio::test]
async fn plain_response_selects_one_body_or_falls_back_to_echo() {
    use futures_lite::StreamExt;
    use serde_json::json;

    let data = json!({"a": 1, "b": 2});

    let mut body = parse_http_command("/b:a:b")
        .await
        .unwrap()
        .build_body_stream(&data);
    assert!(matches!(
        body.next().await.unwrap().unwrap().as_str(),
        Some("a" | "b")
    ));
    assert!(body.next().await.is_none());
    assert!(
        crate::service::HttpCommand::default()
            .build_body_stream(&data)
            .next()
            .await
            .is_none()
    );

    for path in ["/stream", "/sse"] {
        let mut body = parse_http_command(path)
            .await
            .unwrap()
            .build_body_stream(&data);
        assert_eq!(body.next().await.unwrap().unwrap(), json!({"a": 1}));
        assert_eq!(body.next().await.unwrap().unwrap(), json!({"b": 2}));
        assert!(body.next().await.is_none());
    }
}

// 验证 SSE 和 stream 逐块延迟并按序输出，普通响应即使没有响应体也会延迟首次读取。
#[tokio::test]
async fn stream_delays_each_chunk_on_demand() {
    use futures_lite::StreamExt;
    use futures_lite::future::poll_once;

    for path in ["/sse/b:a:b/d:0.1:0.1", "/stream/b:a:b/d:0.1:0.1"] {
        let mut body = parse_http_command(path)
            .await
            .unwrap()
            .build_body_stream(&Value::Null);
        for expected in ["a", "b"] {
            assert!(poll_once(body.next()).await.is_none());
            assert_eq!(body.next().await.unwrap().unwrap(), expected);
        }
        assert!(body.next().await.is_none());
    }

    for path in ["/b:a/d:0.1", "/d:0.1"] {
        let mut body = parse_http_command(path)
            .await
            .unwrap()
            .build_body_stream(&Value::Null);
        assert!(poll_once(body.next()).await.is_none());
    }
}

// 验证脚本抛出异常时，返回的错误保留原始异常信息。
#[tokio::test]
async fn script_failure_preserves_message() {
    crate::service::script::init_script();
    let mut command = crate::service::HttpCommand {
        script: "export default function () { throw 'oops'; }".into(),
        ..Default::default()
    };
    let mut body: BodyStream<Value> = Box::pin(futures_lite::stream::empty());
    let error = execute_script_http_command(&mut command, &mut body, &Value::Null)
        .await
        .err()
        .unwrap();
    assert!(error.to_string().contains("oops"));
}

// 验证 SSE 默认心跳间隔为 15 秒，支持关闭和 120 秒上限。
#[tokio::test]
async fn sse_keep_alive_defaults_and_limits() {
    for (path, seconds) in [("/sse", 15), ("/sse/ka:0", 0), ("/keepalive:120/sse", 120)] {
        assert_eq!(
            parse_http_command(path).await.unwrap().keep_alive,
            std::time::Duration::from_secs(seconds)
        );
    }
}

// 验证 abort 和 delay 支持小数秒和 120 秒上限，并拒绝无效的延迟值。
#[tokio::test]
async fn abort_and_delay_parse_fractional_seconds() {
    parse_http_command("/a:120/d:120:120").await.unwrap();
    let command = parse_http_command("/abort:0.015/delay:0:0.015")
        .await
        .unwrap();
    assert_eq!(command.delay[1].as_millis(), 15);
    assert_eq!(command.abort, Some(command.delay[1]));
    for path in ["/d", "/d:-1", "/delay:NaN", "/d:inf", "/delay:1e30"] {
        assert!(parse_http_command(path).await.is_err(), "{path}");
    }
}
