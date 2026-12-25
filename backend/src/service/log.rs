use super::{LogEvent, LogQueueSender, parse_headers};
use crate::domain::{
    request_interaction::{Direction, Model as Interaction},
    request_log::{Model as RequestLog, Outcome},
};
use crate::utils::{timestamp_or_now, uuid_or_new};
use axum::http::HeaderMap;
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use tokio::{sync::OnceCell, time::Instant};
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
    finished: OnceCell<()>,
}

pub struct RequestGuard {
    started_at: Instant,
    sender: Option<LogQueueSender>,
    status: OnceLock<Status>,
}

impl RequestGuard {
    pub fn new(started_at: Instant, sender: Option<LogQueueSender>) -> Arc<Self> {
        Arc::new(Self {
            started_at,
            sender,
            status: OnceLock::new(),
        })
    }

    pub async fn upsert_log_event(&self, event: LogEvent) {
        let Some(sender) = &self.sender else { return };
        match event {
            LogEvent::Create(mut log) => {
                log.id = uuid_or_new(log.id);
                log.created_at = timestamp_or_now(log.created_at);
                let id = log.id;
                if sender.send(LogEvent::Create(log)).await.is_ok() {
                    let _ = self.status.set(Status {
                        id,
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
                    let _ = sender.send(LogEvent::Update(log)).await;
                    return;
                }
                status
                    .finished
                    .get_or_init(|| async move {
                        log.duration = Some(self.started_at.elapsed().as_secs_f64() * 1000.0);
                        let _ = sender.send(LogEvent::Update(log)).await;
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
                let _ = sender.send(LogEvent::Interaction(row)).await;
            }
        }
    }

    pub fn id(&self) -> Option<Uuid> {
        self.status.get().map(|status| status.id)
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
        if let (Ok(runtime), Some(sender)) =
            (tokio::runtime::Handle::try_current(), self.sender.take())
        {
            let update = RequestLog {
                id: log.id,
                outcome: Some(Outcome::Failed),
                duration: Some(self.started_at.elapsed().as_secs_f64() * 1000.0),
                ..Default::default()
            };
            runtime.spawn(async move {
                let _ = sender.send(LogEvent::Update(update)).await;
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
