use crate::{
    handler::http::handle_http,
    middleware::{IPInfo, cookie::UserInfo},
    repo::{RequestInteractionRepo, RequestLogRepo},
    service::{self, BodyStream, RequestGuard, execute_script_http_command, sse_response},
};
use axum::{
    Extension,
    body::Body,
    extract::Request,
    http::{StatusCode, header::CONTENT_TYPE},
    response::IntoResponse,
};
use futures_lite::StreamExt;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::Instant;

async fn http_response(path: &str) -> axum::response::Response {
    handle_http(
        Extension(UserInfo {
            session_id: String::new(),
        }),
        Extension(IPInfo { ip: String::new() }),
        Request::builder().uri(path).body(Body::empty()).unwrap(),
    )
    .await
    .into_response()
}

// 验证 abort 只中断触发时尚未完成的响应。
#[tokio::test]
async fn abort_interrupts_pending_responses_only() {
    for path in ["/a", "/stream/a", "/abort:0/b:hello", "/d:1/abort:0.02"] {
        let start = Instant::now();
        let response = tokio::time::timeout(Duration::from_millis(500), http_response(path))
            .await
            .unwrap();
        assert!(
            axum::body::to_bytes(response.into_body(), 1024)
                .await
                .is_err(),
            "{path}"
        );
        if path.ends_with("0.02") {
            assert!(start.elapsed() >= Duration::from_millis(20));
        }
    }
    for path in ["/a:1", "/d:0.01/a:1"] {
        let response = tokio::time::timeout(Duration::from_millis(500), http_response(path))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            !axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .is_empty()
        );
    }

    let response = http_response("/b:hello/a:1").await;
    assert_eq!(
        axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap(),
        r#""hello""#
    );
}

// 验证流式响应和 SSE 在首块发出后触发 abort 时，返回一次错误并结束。
#[tokio::test]
async fn abort_interrupts_stream_and_sse_after_first_chunk() {
    for (kind, first) in [("stream", r#""hello""#), ("sse", "data: hello\n\n")] {
        let mut body = http_response(&format!("/{kind}/b:hello:world/d:0:1/a:0.1"))
            .await
            .into_body()
            .into_data_stream();
        assert_eq!(body.next().await.unwrap().unwrap(), first);
        assert!(body.next().await.unwrap().is_err());
        assert!(body.next().await.is_none());
    }
}

// 验证 SSE 等待首条数据时按指定间隔发送心跳，关闭后只发送业务数据。
#[tokio::test]
async fn sse_keep_alive_can_be_configured_or_disabled() {
    let mut body = http_response("/sse/ka:0.01/b:hello/d:1")
        .await
        .into_body()
        .into_data_stream();
    assert_eq!(body.next().await.unwrap().unwrap(), ": keep-alive\n\n");

    let response = http_response("/keepalive:0/sse/b:hello/d:0.02").await;
    assert_eq!(
        axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap(),
        "data: hello\n\n"
    );
}

// 验证无效命令返回 400，不会触发 panic。
#[tokio::test]
async fn invalid_command_returns_bad_request() {
    for path in [
        "/c:999",
        "/sse/ka",
        "/sse/ka:1:2",
        "/sse/keepalive:-1",
        "/sse/ka:120.001",
        "/sse/ka:NaN",
        "/a:-1",
        "/abort:NaN",
        "/a:inf",
        "/a:1:2",
        "/a:1e30",
        "/abort:120.001",
        "/delay:1:120.001",
        "/a:",
    ] {
        let response = http_response(path).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
        let body = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        let error: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(error["success"], false);
        assert!(!error["msg"].as_str().unwrap().is_empty());
    }
}

fn request_guard() -> std::sync::Arc<RequestGuard> {
    let db = crate::infra::get_db();
    RequestGuard::new(
        Instant::now(),
        RequestLogRepo::new(db),
        RequestInteractionRepo::new(db),
    )
}

async fn script_response(script: &str) -> axum::response::Response {
    crate::service::script::init_script();
    let mut command = service::HttpCommand {
        script: script.into(),
        ..Default::default()
    };
    let mut body: BodyStream<Value> = Box::pin(futures_lite::stream::empty());
    execute_script_http_command(&mut command, &mut body, &json!({"path": "/test"}))
        .await
        .unwrap();
    assert_eq!(command.stream.as_deref(), Some("sse"));
    sse_response(body, request_guard(), None, command.keep_alive)
}

// 验证 URL 和脚本生成的 SSE 文本使用相同的编码。
#[tokio::test]
async fn sse_text_is_independent_of_source() {
    let body = service::parse_http_command("/sse/b:hello")
        .await
        .unwrap()
        .build_body_stream(&Value::Null);
    let response = sse_response(body, request_guard(), None, Duration::ZERO);
    for response in [
        response,
        script_response("export default function* () { yield 'hello'; }").await,
    ] {
        assert_eq!(
            axum::body::to_bytes(response.into_body(), 1024)
                .await
                .unwrap(),
            "data: hello\n\n"
        );
    }
}

// 验证脚本生成的 SSE 响应设置正确的内容类型，并按序输出 JSON 对象和纯文本。
#[tokio::test]
async fn script_sse_preserves_json_and_text() {
    let response =
        script_response(r#"export default function* ({path}) { yield {path}; yield "[DONE]"; }"#)
            .await;
    assert_eq!(response.headers()[CONTENT_TYPE], "text/event-stream");
    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(body, "data: {\"path\":\"/test\"}\n\ndata: [DONE]\n\n");
}

// 验证脚本生成的 SSE 命名事件能按行输出多行文本，并保留 JSON 对象、0 和 null。
#[tokio::test]
async fn script_sse_emits_named_events() {
    let response = script_response(
        r#"export default async function* () {
            yield { event: "message_start", data: { type: "message_start" } };
            yield { event: "delta", data: "first\nsecond" };
            yield { event: "count", data: 0 };
            yield { event: "end", data: null };
            yield "[DONE]";
        }"#,
    )
    .await;
    assert_eq!(
        axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap(),
        concat!(
            "event: message_start\ndata: {\"type\":\"message_start\"}\n\n",
            "event: delta\ndata: first\ndata: second\n\n",
            "event: count\ndata: 0\n\n",
            "event: end\ndata: null\n\n",
            "data: [DONE]\n\n",
        )
    );
}

// 验证缺少字段、事件名含换行符或带有额外字段的对象仍作为完整 JSON 数据输出。
#[tokio::test]
async fn script_sse_preserves_other_objects() {
    let response = script_response(
        r#"export default function* () {
            yield { data: 1 };
            yield { event: "only" };
            yield { event: "bad\r\nname", data: 2 };
            yield { event: "other", data: 3, extra: true };
        }"#,
    )
    .await;
    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(
        std::str::from_utf8(&body)
            .unwrap()
            .split_terminator("\n\n")
            .map(
                |line| serde_json::from_str::<Value>(line.strip_prefix("data: ").unwrap()).unwrap()
            )
            .collect::<Vec<_>>(),
        [
            json!({"data": 1}),
            json!({"event": "only"}),
            json!({"event": "bad\r\nname", "data": 2}),
            json!({"event": "other", "data": 3, "extra": true}),
        ]
    );
}

// 验证异步脚本在输出数据后抛出异常时，SSE 通过 error 事件返回原始错误信息。
#[tokio::test]
async fn script_sse_reports_async_failure() {
    let response = script_response(
        "export default async function* () { yield await Promise.resolve(42); throw 'oops'; }",
    )
    .await;
    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(body, "data: 42\n\nevent: error\ndata: oops\n\n");
}

// 验证提前关闭无限 SSE 流后，后续脚本仍能正常执行并返回响应。
#[tokio::test]
async fn script_sse_can_drop_an_unfinished_stream() {
    tokio::time::timeout(Duration::from_secs(3), async {
        let response =
            script_response("export default function* () { while (true) yield 1; }").await;
        let mut body = response.into_body().into_data_stream();
        assert_eq!(body.next().await.unwrap().unwrap(), "data: 1\n\n");
        drop(body);
        let mut command = service::HttpCommand {
            script: "export default function () { return {status: 201, body: 'ok'}; }".into(),
            ..Default::default()
        };
        let mut body: BodyStream<Value> = Box::pin(futures_lite::stream::empty());
        execute_script_http_command(&mut command, &mut body, &json!({}))
            .await
            .unwrap();
        assert_eq!(command.status, 201);
        assert_eq!(body.next().await.unwrap().unwrap(), "ok");
        assert!(body.next().await.is_none());
    })
    .await
    .unwrap();
}

// 验证各编码下的流式响应能整体解码，且收到 gzip 首块时就能读出第一条数据。
#[tokio::test]
async fn stream_uses_one_compressed_response() {
    for encoding in ["gzip", "deflate", "br", "zstd", "identity"] {
        let response = handle_http(
            Extension(UserInfo {
                session_id: String::new(),
            }),
            Extension(IPInfo { ip: String::new() }),
            Request::builder()
                .uri(format!("/stream/b:hello:world/e:{encoding}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .into_response();
        assert_eq!(response.headers()["content-encoding"], encoding);
        let mut body = response.into_body().into_data_stream();
        let mut bytes = body.next().await.unwrap().unwrap().to_vec();
        if encoding == "gzip" {
            use std::io::Read;
            let mut first = [0; 7];
            flate2::read::GzDecoder::new(bytes.as_slice())
                .read_exact(&mut first)
                .unwrap();
            assert_eq!(&first, br#""hello""#);
        }
        while let Some(chunk) = body.next().await {
            bytes.extend_from_slice(&chunk.unwrap());
        }
        assert_eq!(
            crate::utils::get_decompress_byte(encoding, bytes).unwrap(),
            br#""hello""world""#,
            "{encoding}"
        );
    }
}

// 验证普通响应经 gzip 解压后能还原 JSON 字符串或回显的请求路径。
#[tokio::test]
async fn plain_response_compresses_json_strings_and_echo() {
    for path in ["/b:hello/e:gzip", "/e:gzip"] {
        let response = handle_http(
            Extension(UserInfo {
                session_id: String::new(),
            }),
            Extension(IPInfo { ip: String::new() }),
            Request::builder().uri(path).body(Body::empty()).unwrap(),
        )
        .await
        .into_response();
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let value: Value = serde_json::from_slice(
            &crate::utils::get_decompress_byte("gzip", bytes.to_vec()).unwrap(),
        )
        .unwrap();
        if path == "/e:gzip" {
            assert_eq!(value["data"]["path"], path);
        } else {
            assert_eq!(value, "hello");
        }
    }
}
