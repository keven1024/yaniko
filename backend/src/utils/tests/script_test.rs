use crate::utils::ScriptRuntime;
use serde_json::json;
use std::time::{Duration, Instant};

// 异步生成器应等待 sleep 完成，并按顺序产出 1、2、3。
#[tokio::test]
async fn runs_async_generator_and_collects_yields() {
    let mut runtime = ScriptRuntime::new().unwrap();
    let value = runtime.run(
        "export default async function* () { yield 1; await sleep(20); yield await Promise.resolve(2); yield 3; }",
        (),
    ).await.unwrap();
    let Ok(mut generator) = runtime.try_generator(&value) else {
        panic!("expected async generator");
    };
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
        let mut runtime = ScriptRuntime::new().unwrap();
        let value = runtime.run(source, &props).await.unwrap();
        assert_eq!(value.to_json(&mut runtime.context).unwrap(), Some(props));
    }
}

// 默认导出不符合要求时应报错，模块执行和异步调用失败时应保留原始错误信息。
#[tokio::test]
async fn rejects_invalid_exports_and_propagates_errors() {
    for (source, message) in [
        ("function handle() {}", "default function"),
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

// cmd 应同步返回有序的命令和参数数组，保留空参数并还原转义分隔符。
#[tokio::test]
async fn splits_script_commands() {
    let mut runtime = ScriptRuntime::new().unwrap();
    let value = runtime
        .run(
            "export default path => cmd(path).map(([name, args]) => [name, args])",
            r"abort/header:key:a\:b\/c/body::ok",
        )
        .await
        .unwrap();
    assert_eq!(
        value.to_json(&mut runtime.context).unwrap(),
        Some(json!([
            ["abort", []],
            ["header", ["key", "a:b/c"]],
            ["body", ["", "ok"]]
        ]))
    );
}

// cmd 收到非字符串路径时应抛出类型错误。
#[tokio::test]
async fn rejects_invalid_command_path() {
    let err = ScriptRuntime::new()
        .unwrap()
        .run("export default () => cmd(null)", ())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("TypeError"), "{err}");
}
