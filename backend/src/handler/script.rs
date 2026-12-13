use axum::{
    Extension, Json,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sea_orm::{ColumnTrait, Condition};
use serde::Deserialize;
use serde_json::json;

use crate::{middleware::cookie::UserInfo, repo::script, schema::script::Column};

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    offset: u64,
    #[serde(default)]
    limit: u64,
}

pub async fn handle_script_list(
    Extension(user_info): Extension<UserInfo>,
    Query(query): Query<ListQuery>,
) -> Response {
    match script::list(
        Condition::all().add(Column::SessionId.eq(user_info.session_id)),
        query.offset,
        if query.limit == 0 { 20 } else { query.limit },
    )
    .await
    {
        Ok(scripts) => Json(json!({ "success": true, "data": scripts })).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "msg": error.to_string() })),
        )
            .into_response(),
    }
}

/// 保存脚本并返回脚本 ID。
pub async fn handle_script_create(
    Extension(user_info): Extension<UserInfo>,
    source: String,
) -> Response {
    match script::create(&user_info.session_id, &source).await {
        Ok(script) => (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "id": script.id,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "success": false,
                "msg": error.to_string(),
            })),
        )
            .into_response(),
    }
}
