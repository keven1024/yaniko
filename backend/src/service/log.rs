use super::parse_headers;
use crate::{
    domain::request_interaction::{Direction, Model as Interaction},
    domain::request_log::{Model as RequestLog, Outcome, Protocol},
    repo::{request_interaction, request_log},
    schema::request_log::Column,
};
use axum::http::{HeaderMap, StatusCode, header::CONTENT_TYPE, request::Parts};
use sea_orm::{ColumnTrait, Condition};
use serde_json::{Value, json};
use std::{
    error::Error,
    sync::{Arc, OnceLock},
};
use tokio::time::Instant;
use uuid::Uuid;

pub async fn create_http_request_log(
    session_id: String,
    ip: String,
    parts: &Parts,
    request_body: Value,
    status: StatusCode,
    response_headers: &HeaderMap,
    response_body: Value,
) -> Result<RequestLog, Box<dyn Error + Send + Sync>> {
    request_log::create(RequestLog {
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

pub struct RequestGuard {
    pub id: OnceLock<Uuid>,
    started_at: Instant,
}

impl RequestGuard {
    pub fn new(started_at: Instant) -> Arc<Self> {
        Arc::new(Self {
            id: OnceLock::new(),
            started_at,
        })
    }

    pub fn finish(&self, outcome: Outcome) -> impl Future<Output = ()> + 'static {
        let id = self.id.get().copied();
        let duration = self.started_at.elapsed().as_secs_f64() * 1000.0;
        async move {
            let Some(id) = id else { return };
            let log = RequestLog {
                outcome: Some(outcome),
                duration: Some(duration),
                ..Default::default()
            };
            let condition = Condition::all()
                .add(Column::Id.eq(id))
                .add(Column::Outcome.is_null());
            if let Err(error) = request_log::update(log, condition).await {
                tracing::warn!(%error, %id, "failed to update request log");
            }
        }
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(self.finish(Outcome::Failed));
        }
    }
}

pub async fn log_response_chunk(id: Option<Uuid>, index: usize, chunk: Value) {
    let Some(id) = id else {
        return;
    };
    if let Err(error) = request_interaction::create(Interaction {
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
