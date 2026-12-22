use crate::utils::{ScriptOutput, ScriptRuntime};
use serde_json::json;
use std::time::{Duration, Instant};

// 异步生成器应等待 sleep 完成，并按顺序产出 1、2、3。
#[tokio::test]
async fn runs_async_generator_and_collects_yields() {
    let ScriptOutput::Generator(mut generator) = ScriptRuntime::new().unwrap().run(
        "export default async function* () { yield 1; await sleep(20); yield await Promise.resolve(2); yield 3; }",
        (),
    )
    .await
    .unwrap() else { panic!("expected generator") };
    let mut yielded = Vec::new();
    let start = Instant::now();
    while let Some(value) = generator.next().await.unwrap() {
        yielded.push(value);
    }
    assert!(start.elapsed() >= Duration::from_millis(20));
    assert_eq!(json!(yielded), json!([1, 2, 3]));
}

// 不同写法的默认导出函数都应收到请求参数，并返回相同的路径。
#[tokio::test]
async fn calls_default_export_with_request_data() {
    for source in [
        "export default ({path}) => ({path})",
        "function reply(data) { return data; } export default reply",
        "export default async function (data) { await sleep(1); return data; }",
    ] {
        let props = json!({"path": "/test"});
        let ScriptOutput::Value(value) = ScriptRuntime::new()
            .unwrap()
            .run(source, &props)
            .await
            .unwrap()
        else {
            panic!("expected JSON value")
        };
        assert_eq!(value, props);
    }
}

// 默认导出或返回值不符合要求时应报错，模块执行和异步调用失败时应保留原始错误信息。
#[tokio::test]
async fn rejects_invalid_exports_and_propagates_errors() {
    for (source, message) in [
        ("function handle() {}", "default function"),
        ("export default () => 42", "expected JavaScript object"),
        ("export default 42", "default function"),
        (
            "throw 'module failed'; export default () => ({})",
            "module failed",
        ),
        (
            "export default async function () { throw 'call failed'; }",
            "call failed",
        ),
    ] {
        let Err(err) = ScriptRuntime::new().unwrap().run(source, ()).await else {
            panic!("expected error for {source}")
        };
        assert!(err.to_string().contains(message), "{err}");
    }
}
