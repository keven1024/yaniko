use super::response;
use crate::{infra::get_db, repo::StatRepo};
use axum::{extract::Query, http::StatusCode, response::Response};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct StatQuery {
    start_time: Option<i64>,
    end_time: Option<i64>,
}

pub async fn handle_basic_stat() -> Response {
    match StatRepo::new(get_db()).basic().await {
        Ok(stat) => response::ok(stat),
        Err(error) => {
            tracing::error!(%error, "failed to get basic statistics");
            response::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to get basic statistics",
            )
        }
    }
}

pub async fn handle_chart_stat(Query(query): Query<StatQuery>) -> Response {
    let end = query
        .end_time
        .unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
    let start = query
        .start_time
        .unwrap_or_else(|| end.saturating_sub(86_400_000));
    if start > end || end.checked_sub(start).is_none() {
        return response::error(StatusCode::BAD_REQUEST, "Invalid time range");
    }
    match StatRepo::new(get_db()).chart(start, end).await {
        Ok(stat) => response::ok(stat),
        Err(error) => {
            tracing::error!(%error, "failed to get request statistics");
            response::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to get request statistics",
            )
        }
    }
}
