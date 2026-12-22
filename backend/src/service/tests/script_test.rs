use crate::service::script::{ScriptResult, execute_script, init_script, script_stream};
use futures_lite::{StreamExt, future::poll_once};
use serde_json::Value;
use tokio::sync::mpsc::{self, error::TryRecvError};

// 验证每次读取只请求一次 yield，不预取下一项，丢弃流时关闭待回复通道和请求通道。
#[tokio::test]
async fn only_requests_one_yield_per_read() {
    // 响应流通过 tx 请求下一项，测试通过 requests 模拟生成器接收请求。
    let (tx, mut requests) = mpsc::channel(1);
    let mut body = script_stream(tx);

    // 只创建流还未读取时，生成器应收不到请求。
    assert!(matches!(requests.try_recv(), Err(TryRecvError::Empty)));

    // 首次轮询发出读取请求。生成器尚未回复，读取处于 Pending，poll_once 返回 None。
    assert!(poll_once(body.next()).await.is_none());

    // 取出请求，通过它携带的回复通道模拟生成器执行 yield null。
    requests
        .try_recv()
        .unwrap()
        .send(Ok(Some(Value::Null)))
        .unwrap();

    // 继续读取，确认收到的是 JSON null，流仍可继续读取。
    assert_eq!(body.next().await.unwrap().unwrap(), Value::Null);
    // 第一项返回后，响应流不应主动预取第二项。
    assert!(matches!(requests.try_recv(), Err(TryRecvError::Empty)));

    // 请求第二项，保留回复通道，暂不返回数据。
    assert!(poll_once(body.next()).await.is_none());
    let reply = requests.try_recv().unwrap();

    // 模拟客户端在等待第二项时断开连接。
    drop(body);
    // 当前请求的回复已无人接收。
    assert!(reply.is_closed());
    // 请求通道也已断开，生成器不会再收到读取请求。
    assert!(matches!(
        requests.try_recv(),
        Err(TryRecvError::Disconnected)
    ));
}

#[tokio::test]
async fn deserializes_each_yield_as_requested() {
    init_script();
    let ScriptResult::Stream(mut body) = execute_script::<Value, u8>(
        "export default function* () { yield 42; yield 256; }".into(),
        (),
    )
    .await
    .unwrap() else {
        panic!("expected a stream")
    };
    assert_eq!(body.next().await.unwrap().unwrap(), 42);
    assert!(body.next().await.unwrap().is_err());
    assert!(body.next().await.is_none());
}
