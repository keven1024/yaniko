use super::{LogEvent, LogQueue, parse_headers};
use crate::domain::{
    request_interaction::{Direction, Model as Interaction},
    request_log::{Model as RequestLog, Outcome},
};
use crate::utils::{timestamp_or_now, uuid_or_new};
use axum::http::HeaderMap;
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use tokio::{
    sync::{OnceCell, mpsc::Sender},
    time::Instant,
};
use uuid::Uuid;

impl LogEvent {
    pub fn interaction(direction: Direction, index: usize, content: Value) -> Self {
        Self::Interaction(Interaction {
            direction,
            payload: json!({"index": index, "content": content}),
            ..Default::default()
        })
    }
}

struct Status {
    id: Uuid,
    sender: Sender<LogEvent>,
    finished: OnceCell<()>,
}

pub struct RequestGuard {
    started_at: Instant,
    queue: Option<LogQueue>,
    status: OnceLock<Status>,
}

impl RequestGuard {
    pub fn new(started_at: Instant, queue: Option<LogQueue>) -> Arc<Self> {
        Arc::new(Self {
            started_at,
            queue,
            status: OnceLock::new(),
        })
    }

    pub async fn upsert_log_event(&self, event: LogEvent) {
        match event {
            LogEvent::Create(mut log) => {
                let Some(sender) = self.queue.as_ref().and_then(LogQueue::sender) else {
                    return;
                };
                log.id = uuid_or_new(log.id);
                log.created_at = timestamp_or_now(log.created_at);
                let id = log.id;
                if sender.send(LogEvent::Create(log)).await.is_ok() {
                    let _ = self.status.set(Status {
                        id,
                        sender,
                        finished: OnceCell::new(),
                    });
                }
            }
            LogEvent::Update(mut log) => {
                let Some(status) = self.status.get() else {
                    return;
                };
                log.id = status.id;
                if log.outcome.is_none() {
                    log.duration = None;
                    let _ = status.sender.send(LogEvent::Update(log)).await;
                    return;
                }
                status
                    .finished
                    .get_or_init(|| async move {
                        log.duration = Some(self.started_at.elapsed().as_secs_f64() * 1000.0);
                        let _ = status.sender.send(LogEvent::Update(log)).await;
                    })
                    .await;
            }
            LogEvent::Interaction(mut row) => {
                let Some(status) = self.status.get() else {
                    return;
                };
                row.id = uuid_or_new(row.id);
                row.request_log_id = status.id;
                row.created_at = timestamp_or_now(row.created_at);
                let _ = status.sender.send(LogEvent::Interaction(row)).await;
            }
        }
    }

    pub fn id(&self) -> Option<Uuid> {
        self.status.get().map(|status| status.id)
    }

    pub async fn closed(&self) {
        match &self.queue {
            Some(queue) => queue.closed().await,
            None => std::future::pending().await,
        }
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        let Some(log) = self.status.take() else {
            return;
        };
        if log.finished.initialized() {
            return;
        }
        // Drop 无法 await，发送端随任务保留到失败事件入队。
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let update = RequestLog {
                id: log.id,
                outcome: Some(Outcome::Failed),
                duration: Some(self.started_at.elapsed().as_secs_f64() * 1000.0),
                ..Default::default()
            };
            runtime.spawn(async move {
                let _ = log.sender.send(LogEvent::Update(update)).await;
            });
        }
    }
}

pub fn build_http_payload(
    request_headers: &HeaderMap,
    request_body: Value,
    response_headers: &HeaderMap,
    response_body: Value,
) -> Value {
    json!({
        "request": {
            "header": parse_headers(request_headers),
            "body": request_body,
        },
        "respond": {
            "header": parse_headers(response_headers),
            "body": response_body,
        },
    })
}
