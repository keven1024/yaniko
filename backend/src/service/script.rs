use super::BodyStream;
use crate::utils;
use async_stream::try_stream;
use serde::{Serialize, de::DeserializeOwned};
use std::sync::OnceLock;
use std::{error::Error, io};
use tokio::{
    runtime::Builder,
    sync::{mpsc, oneshot},
    task::LocalSet,
};

type NextRequest<T> = oneshot::Sender<io::Result<Option<T>>>;

pub enum ScriptResult<T, Chunk> {
    Value(T),
    Stream(BodyStream<Chunk>),
}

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

pub async fn execute_script<T, Chunk>(
    script: String,
    props: impl Serialize + Send + 'static,
) -> Result<ScriptResult<T, Chunk>, Box<dyn Error + Send + Sync>>
where
    T: DeserializeOwned + Send + 'static,
    Chunk: DeserializeOwned + Send + 'static,
{
    let (tx, rx) = oneshot::channel();

    EXECUTOR
        .get()
        .ok_or("script executor not initialized")?
        .send(Box::new(move || {
            tokio::task::spawn_local(async move {
                let _ = tx.send(run(script, props).await);
            });
        }))
        .await
        .map_err(|_| "script executor closed")?;

    rx.await?
}

async fn run<T: DeserializeOwned, Chunk: DeserializeOwned + Send + 'static>(
    script: String,
    props: impl Serialize,
) -> Result<ScriptResult<T, Chunk>, Box<dyn Error + Send + Sync>> {
    let (executor, mut context) = utils::get_context().map_err(|e| e.to_string())?;
    let props = serde_json::to_string(&props)?;
    let value = utils::run_script(
        &executor,
        &mut context,
        &format!("{script}\nhandle({props});"),
    )
    .await
    .map_err(|e| e.to_string())?;

    if let Some(generator) = utils::ScriptGenerator::from_value(&value, &mut context) {
        let (tx, mut requests) = mpsc::channel::<NextRequest<Chunk>>(1);
        tokio::task::spawn_local(async move {
            // 每次响应体请求下一块时才推进生成器。
            while let Some(mut reply) = requests.recv().await {
                let result = tokio::select! {
                    biased;
                    _ = reply.closed() => return,
                    result = generator.next(&executor, &mut context) => result
                        .map_err(|e| io::Error::other(e.to_string()))
                        .and_then(|item| item.map(serde_json::from_value).transpose().map_err(io::Error::from)),
                };
                let done = !matches!(result, Ok(Some(_)));
                if reply.send(result).is_err() || done {
                    break;
                }
            }
        });
        return Ok(ScriptResult::Stream(script_stream(tx)));
    }

    if !value.is_object() {
        return Err("expected JavaScript object".into());
    }
    let json = value
        .to_json(&mut context)
        .map_err(|e| e.to_string())?
        .ok_or("cannot convert JavaScript value to JSON")?;
    Ok(ScriptResult::Value(serde_json::from_value(json)?))
}

pub(super) fn script_stream<T: Send + 'static>(tx: mpsc::Sender<NextRequest<T>>) -> BodyStream<T> {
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
