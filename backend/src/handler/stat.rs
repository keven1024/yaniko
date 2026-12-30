use super::response;
use crate::{infra::get_db, repo::StatRepo, schema::request_log::Column};
use axum::{extract::Query, http::StatusCode, response::Response};
use sea_orm::{ColumnTrait, Condition};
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
