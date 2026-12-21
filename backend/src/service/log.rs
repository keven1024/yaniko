use super::parse_headers;
use crate::{
    domain::request_interaction::{Direction, Model as Interaction},
    domain::request_log::{Model as RequestLog, Outcome, Protocol},
    repo::{RequestInteractionRepo, RequestLogRepo},
    schema::request_log::Column,
};
use axum::http::{HeaderMap, StatusCode, header::CONTENT_TYPE, request::Parts};
use sea_orm::{ColumnTrait, Condition};
use serde_json::{Value, json};
use std::{
    error::Error,
    sync::{Arc, OnceLock},
};
use tokio::{sync::OnceCell, time::Instant};
use uuid::Uuid;

pub struct RequestGuard {
    pub id: OnceLock<Uuid>,
    outcome: Arc<OnceCell<Outcome>>,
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
            outcome: Arc::default(),
            started_at,
            log_repo,
            interaction_repo,
        })
    }

    pub async fn create_http_request_log(
        &self,
        session_id: String,
        ip: String,
        parts: &Parts,
        request_body: Value,
        status: StatusCode,
        response_headers: &HeaderMap,
        response_body: Value,
    ) -> Result<RequestLog, Box<dyn Error + Send + Sync>> {
        self.log_repo
            .create(RequestLog {
                session_id,
                method: parts.method.to_string(),
                protocol: if request_body["type"] == "grpc" {
                    Protocol::Grpc
                } else if response_headers
                    .get(CONTENT_TYPE)
                    .is_some_and(|v| v == "text/event-stream")
                {
                    Protocol::Sse
                } else {
                    Protocol::Http
                },
                status: status.as_u16(),
                path: parts.uri.path().to_owned(),
                ip,
                payload: json!({
                    "request": {
                        "header": parse_headers(&parts.headers),
                        "body": request_body,
                    },
                    "respond": {
                        "header": parse_headers(response_headers),
                        "body": response_body,
                    },
                }),
                ..Default::default()
            })
            .await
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
        let state = Arc::clone(&self.outcome);
        let log_repo = self.log_repo;
        let duration = self.started_at.elapsed().as_secs_f64() * 1000.0;
        async move {
            let Some(id) = id else { return };
            if let Err(error) = state
                .get_or_try_init(async || {
                    let log = RequestLog {
                        outcome: Some(outcome),
                        duration: Some(duration),
                        ..Default::default()
                    };
                    let condition = Condition::all()
                        .add(Column::Id.eq(id))
                        .add(Column::Outcome.is_null());
                    log_repo.update(log, condition).await.map(|_| outcome)
                })
                .await
            {
                tracing::warn!(%error, %id, "failed to update request log");
            }
        }
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        if self.outcome.initialized() || self.id.get().is_none() {
            return;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(self.finish(Outcome::Failed));
        }
    }
}
