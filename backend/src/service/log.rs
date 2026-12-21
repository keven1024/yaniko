use super::parse_headers;
use crate::{
    domain::request_interaction::{Direction, Model as Interaction},
    domain::request_log::{Model as RequestLog, Outcome, Protocol},
    repo::{RequestInteractionRepo, RequestLogRepo},
};
use axum::http::{HeaderMap, StatusCode, request::Parts};
use serde_json::{Value, json};
use std::{
    error::Error,
    sync::{Arc, OnceLock},
};
use tokio::{sync::OnceCell, time::Instant};
use uuid::Uuid;

pub struct RequestGuard {
    pub id: OnceLock<Uuid>,
    finished: Arc<OnceCell<()>>,
    started_at: Instant,
    log_repo: RequestLogRepo<'static>,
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
            started_at,
            log_repo,
            interaction_repo,
        })
    }

    pub async fn upsert_http_request_log(
        &self,
        session_id: String,
        ip: String,
        parts: &Parts,
        protocol: Protocol,
        status: StatusCode,
        payload: Value,
        outcome: Option<Outcome>,
    ) -> Result<RequestLog, Box<dyn Error + Send + Sync>> {
        let log = self
            .log_repo
            .upsert(RequestLog {
                id: self.id.get().copied().unwrap_or_default(),
                session_id,
                method: parts.method.to_string(),
                protocol,
                status: status.as_u16(),
                outcome,
                duration: outcome.map(|_| self.started_at.elapsed().as_secs_f64() * 1000.0),
                path: parts.uri.path().to_owned(),
                ip,
                payload,
                ..Default::default()
            })
            .await?;
        let _ = self.id.set(log.id);
        if outcome.is_some() {
            let _ = self.finished.set(());
        }
        Ok(log)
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

    pub fn finish(&self, outcome: Outcome) -> impl Future<Output = ()> + 'static {
        let id = self.id.get().copied();
        let state = Arc::clone(&self.finished);
        let log_repo = self.log_repo;
        let duration = self.started_at.elapsed().as_secs_f64() * 1000.0;
        async move {
            let Some(id) = id else { return };
            if let Err(error) = state
                .get_or_try_init(|| log_repo.finish(id, outcome, duration))
                .await
            {
                tracing::warn!(%error, %id, "failed to update request log");
            }
        }
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        if self.finished.initialized() || self.id.get().is_none() {
            return;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(self.finish(Outcome::Failed));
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
