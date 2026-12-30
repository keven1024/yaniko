use super::response;
use crate::{config::get_config, infra::get_db, repo::SystemRepo};
use axum::{extract::Query, http::StatusCode, response::Response};
use serde::Deserialize;
use serde_json::json;

pub async fn handle_system_config() -> Response {
    let config = get_config();
    response::ok(json!({
        "url": config.url,
        "about": config.about,
        "log": { "expiration": config.log.expiration },
        "prefix": { "expiration": config.prefix.expiration, "max": config.prefix.max },
        "script": {
            "expiration": config.script.expiration,
            "max": config.script.max,
            "examples": config.script.examples,
        },
    }))
}

#[derive(Deserialize)]
pub struct ChartQuery {
    start_time: Option<i64>,
    end_time: Option<i64>,
}

pub async fn handle_system_basic() -> Response {
    match SystemRepo::new(get_db()).basic().await {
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

pub async fn handle_system_chart(Query(query): Query<ChartQuery>) -> Response {
    let end = query
        .end_time
        .unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
    let start = query
        .start_time
        .unwrap_or_else(|| end.saturating_sub(86_400_000));
    if start > end || end.checked_sub(start).is_none() {
        return response::error(StatusCode::BAD_REQUEST, "Invalid time range");
    }
    match SystemRepo::new(get_db()).chart(start, end).await {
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
