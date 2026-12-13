use axum::{
    Extension, Json,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sea_orm::{ColumnTrait, Condition};
use serde::Deserialize;
use serde_json::json;

use crate::{middleware::cookie::UserInfo, repo::request_log, schema::request_log::Column};

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    offset: u64,
    #[serde(default)]
    limit: u64,
}

pub async fn handle_log_list(
    Extension(user_info): Extension<UserInfo>,
    Query(query): Query<ListQuery>,
) -> Response {
    match request_log::list(
        Condition::all().add(Column::SessionId.eq(user_info.session_id)),
        query.offset,
        if query.limit == 0 { 20 } else { query.limit },
    )
    .await
    {
        Ok(logs) => Json(json!({ "success": true, "data": logs })).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "msg": error.to_string() })),
        )
            .into_response(),
    }
}
