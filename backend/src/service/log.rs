use super::parse_headers;
use crate::{
    domain::request_interaction::{Direction, Model as Interaction},
    domain::request_log::{Model as RequestLog, Outcome},
    infra::DbResult,
    repo::{RequestInteractionRepo, RequestLogRepo},
};
use axum::http::HeaderMap;
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use tokio::{sync::OnceCell, time::Instant};
use uuid::Uuid;

pub struct RequestGuard {
    id: OnceLock<Uuid>,
    finished: Arc<OnceCell<Uuid>>,
    log_repo: RequestLogRepo<'static>,
    started_at: Instant,
    interaction_repo: RequestInteractionRepo<'static>,
}

impl RequestGuard {
    pub fn new(
        started_at: Instant,
        log_repo: RequestLogRepo<'static>,
        interaction_repo: RequestInteractionRepo<'static>,
    ) -> Arc<Self> {
        Arc::new(Self {
            id: OnceLock::new(),
            finished: Arc::default(),
            log_repo,
            started_at,
            interaction_repo,
        })
    }

    pub async fn create_request_log(&self, log: RequestLog) -> DbResult<RequestLog> {
        let log = self.log_repo.create(log).await?;
        let _ = self.id.set(log.id);
        Ok(log)
    }

    pub fn update_request_log(
        &self,
        outcome: Option<Outcome>,
        payload: Option<Value>,
    ) -> impl Future<Output = Option<Uuid>> + 'static {
        let id = self.id.get().copied();
        let finished = Arc::clone(&self.finished);
        let log_repo = self.log_repo;
        let duration = outcome.map(|_| self.started_at.elapsed().as_secs_f64() * 1000.0);
        async move {
            let id = id?;
            let save = || async {
                log_repo
                    .update(RequestLog {
                        id,
                        outcome,
                        duration,
                        payload: payload.unwrap_or_default(),
                        ..Default::default()
                    })
                    .await
                    .map(|log| log.id)
            };
            let result = if outcome.is_some() {
                finished.get_or_try_init(save).await.copied()
            } else {
                save().await
            };
            result
                .inspect_err(|error| {
                    tracing::warn!(%error, request_log_id = %id, "failed to save request log");
                })
                .ok()
        }
    }

    pub async fn create_interaction_log(&self, index: usize, chunk: Value) {
        let Some(id) = self.id.get().copied() else {
            return;
        };
        if let Err(error) = self
            .interaction_repo
            .create(Interaction {
                request_log_id: id,
                direction: Direction::Outbound,
                payload: json!({"index": index, "content": chunk}),
                ..Default::default()
            })
            .await
        {
            tracing::warn!(%error, request_log_id = %id, index, "failed to save request interaction");
        }
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        if self.finished.initialized() || self.id.get().is_none() {
            return;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(self.update_request_log(Some(Outcome::Failed), None));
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
