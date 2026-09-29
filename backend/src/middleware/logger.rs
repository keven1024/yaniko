use axum::{extract::Request, middleware::Next, response::Response};
use std::time::Instant;
use tracing::info;

pub async fn logger_middleware(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let started_at = Instant::now();

    let response = next.run(request).await;

    info!(
        method = %method,
        uri = %uri,
        duration_ms = started_at.elapsed().as_millis(),
        "request:"
    );

    response
}
