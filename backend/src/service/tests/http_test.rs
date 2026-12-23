use crate::service::parse_http_command;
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
    let error = command.execute_script(&Value::Null).await.err().unwrap();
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

// 普通脚本响应转换为单项流后仍应遵守路径延迟，保留 JSON 对象。
#[tokio::test]
async fn script_body_keeps_path_delay() {
    use futures_lite::StreamExt;
    crate::service::script::init_script();
    let mut command = parse_http_command("/d:0.01").await.unwrap();
    command.script = "export default () => ({body: {ok: true}})".into();
    let mut body = command.execute_script(&Value::Null).await.unwrap();
    let start = tokio::time::Instant::now();
    assert_eq!(
        body.next().await.unwrap().unwrap(),
        serde_json::json!({"ok": true})
    );
    assert!(start.elapsed() >= std::time::Duration::from_millis(10));
    assert!(body.next().await.is_none());
}

// 脚本指定普通分块流时应覆盖路径的 SSE，并保留响应元数据和方法的 this。
#[tokio::test]
async fn script_stream_keeps_response_metadata() {
    use futures_lite::StreamExt;
    crate::service::script::init_script();
    let mut command = parse_http_command("/sse").await.unwrap();
    command.script = r#"export default async function () { return Object.freeze({
        status: 202, headers: {"x-test": "ok"}, encoding: "gzip", protocol: "stream",
        async *body() { yield this.status; yield await Promise.resolve("done"); }
    }); }"#
        .into();
    let mut body = command.execute_script(&Value::Null).await.unwrap();
    assert_eq!(command.stream.as_deref(), Some("stream"));
    assert_eq!(command.status, 202);
    assert_eq!(command.headers["x-test"], "ok");
    assert_eq!(command.headers["content-encoding"], "gzip");
    assert_eq!(body.next().await.unwrap().unwrap(), 202);
    assert_eq!(body.next().await.unwrap().unwrap(), "done");
    assert!(body.next().await.is_none());
}

// 生成器实例沿用路径协议，显式 http 覆盖路径，普通值也可以作为单条 SSE 发送。
#[tokio::test]
async fn script_protocol_overrides_path() {
    use futures_lite::StreamExt;
    crate::service::script::init_script();
    for (path, fields, expected) in [
        ("/", "*body() { yield 1 }", None),
        (
            "/stream",
            "body: (function* () { yield 1 })()",
            Some("stream"),
        ),
        (
            "/stream",
            "protocol: 'http', async body() { return 1 }",
            None,
        ),
        ("/stream", "protocol: 'sse', body: 1", Some("sse")),
        ("/", "protocol: 'ws', *body() { yield 1 }", Some("ws")),
    ] {
        let mut command = parse_http_command(path).await.unwrap();
        command.script = format!("export default () => ({{ {fields} }})");
        let mut body = command.execute_script(&Value::Null).await.unwrap();
        assert_eq!(command.stream.as_deref(), expected);
        assert_eq!(body.next().await.unwrap().unwrap(), 1);
        assert!(body.next().await.is_none());
    }
}

// 数组、函数和生成器都是对象，HTTP 应读取它们的 body 属性。
#[tokio::test]
async fn accepts_object_responses() {
    use futures_lite::StreamExt;
    crate::service::script::init_script();
    for object in ["[]", "() => {}", "(function* () {})()"] {
        let mut command = crate::service::HttpCommand {
            script: format!("export default () => Object.assign({object}, {{body: 42}})"),
            ..Default::default()
        };
        let mut body = command.execute_script(&Value::Null).await.unwrap();
        assert_eq!(body.next().await.unwrap().unwrap(), 42);
    }
}

// body 应先于其他字段读取且只读一次，生成器自身的属性无需序列化。
#[tokio::test]
async fn resolves_body_before_response_fields() {
    use futures_lite::StreamExt;
    crate::service::script::init_script();
    let mut command = crate::service::HttpCommand {
        script: r#"export default () => {
            let reads = 0;
            return {
                status: 200,
                get unused() { throw Error("unexpected read") },
                get body() {
                    this.status += ++reads;
                    return Object.assign((function* () { yield reads })(), { extra: 1n });
                }
            };
        }"#
        .into(),
        ..Default::default()
    };
    let mut body = command.execute_script(&Value::Null).await.unwrap();
    assert_eq!(command.status, 201);
    assert_eq!(body.next().await.unwrap().unwrap(), 1);
}

// 非对象返回值、未知协议和普通 HTTP 搭配生成器时应明确报错。
#[tokio::test]
async fn rejects_invalid_script_response() {
    crate::service::script::init_script();
    for (script, message) in [
        ("export default () => 42", "expected JavaScript object"),
        (
            "export default () => ({protocol: 'unknown'})",
            "protocol must be",
        ),
        (
            "export default () => ({protocol: 'http', *body() {}})",
            "cannot use a generator",
        ),
    ] {
        let mut command = crate::service::HttpCommand {
            script: script.into(),
            ..Default::default()
        };
        let error = command.execute_script(&Value::Null).await.err().unwrap();
        assert!(error.to_string().contains(message), "{error}");
    }
}
