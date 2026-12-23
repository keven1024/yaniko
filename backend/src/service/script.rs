use super::BodyStream;
use crate::utils::{ScriptGeneratorRuntime, ScriptRuntime};
use async_stream::try_stream;
use boa_engine::JsValue;
use serde::{Serialize, de::DeserializeOwned};
use std::sync::OnceLock;
use std::{error::Error, io};
use tokio::{
    runtime::Builder,
    sync::{mpsc, oneshot},
    task::LocalSet,
};

type NextRequest<T> = oneshot::Sender<io::Result<Option<T>>>;

type Job = Box<dyn FnOnce() + Send>;

static EXECUTOR: OnceLock<mpsc::Sender<Job>> = OnceLock::new();

pub fn init_script() {
    EXECUTOR.get_or_init(|| {
        let (tx, mut rx) = mpsc::channel::<Job>(256);

        std::thread::spawn(move || {
            let runtime = Builder::new_current_thread().enable_all().build().unwrap();

            LocalSet::new().block_on(&runtime, async move {
                while let Some(job) = rx.recv().await {
                    job();
                }
            });
        });

        tx
    });
}

pub async fn execute_script<T: Send + 'static>(
    script: String,
    props: impl Serialize + Send + 'static,
    parse: impl AsyncFnOnce(ScriptRuntime, JsValue) -> Result<T, Box<dyn Error>> + Send + 'static,
) -> Result<T, Box<dyn Error + Send + Sync>> {
    let (tx, rx) = oneshot::channel();

    EXECUTOR
        .get()
        .ok_or("script executor not initialized")?
        .send(Box::new(move || {
            tokio::task::spawn_local(async move {
                // Boa 的值和上下文只能在脚本线程内使用。
                let result = async {
                    let mut runtime = ScriptRuntime::new()?;
                    let value = runtime.run(&script, props).await?;
                    parse(runtime, value).await
                }
                .await;
                let _ = tx.send(result.map_err(|e| e.to_string()));
            });
        }))
        .await
        .map_err(|_| "script executor closed")?;

    Ok(rx.await??)
}

async fn run<T: DeserializeOwned, Chunk: DeserializeOwned + Send + 'static>(
    script: String,
    props: impl Serialize,
) -> Result<ScriptResult<T, Chunk>, Box<dyn Error + Send + Sync>> {
    let mut generator = match utils::ScriptRuntime::new()
        .map_err(|e| e.to_string())?
        .run(&script, props)
        .await
        .map_err(|e| e.to_string())?
    {
        utils::ScriptOutput::Value(value) => {
            return Ok(ScriptResult::Value(serde_json::from_value(value)?));
        }
        utils::ScriptOutput::Generator(generator) => generator,
    };

    let (tx, mut requests) = mpsc::channel::<NextRequest<Chunk>>(1);
    tokio::task::spawn_local(async move {
        // 每次响应体请求下一块时才推进生成器。
        while let Some(mut reply) = requests.recv().await {
            let result = tokio::select! {
                biased;
                _ = reply.closed() => return,
                result = generator.next() => result
                    .map_err(|e| io::Error::other(e.to_string()))
                    .and_then(|item| item.map(serde_json::from_value).transpose().map_err(io::Error::from)),
            };
            let done = !matches!(result, Ok(Some(_)));
            if reply.send(result).is_err() || done {
                break;
            }
        }
    });
    Ok(ScriptResult::Stream(script_stream(tx)))
}

pub fn script_stream<T: Send + 'static>(tx: mpsc::Sender<NextRequest<T>>) -> BodyStream<T> {
    Box::pin(try_stream! {
        loop {
            let (reply, result) = oneshot::channel();
            tx.send(reply).await.map_err(|_| io::Error::other("generator closed"))?;
            match result.await.map_err(io::Error::other)?? {
                Some(chunk) => yield chunk,
                None => break,
            }
        }
    })
}
