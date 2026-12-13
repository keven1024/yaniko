use super::response;
use axum::{Extension, extract::Query, http::StatusCode, response::Response};
use sea_orm::{ColumnTrait, Condition};
use serde::Deserialize;
use serde_json::json;

use crate::{middleware::cookie::UserInfo, repo::script, schema::script::Column};

#[derive(Deserialize)]
pub struct ListQuery {
    offset: Option<u64>,
    limit: Option<u64>,
}

pub async fn handle_script_list(
    Extension(user_info): Extension<UserInfo>,
    Query(query): Query<ListQuery>,
) -> Response {
    return match script::list(
        Condition::all().add(Column::SessionId.eq(user_info.session_id)),
        query.offset.unwrap_or_default(),
        query.limit.filter(|limit| *limit != 0).unwrap_or(20),
    )
    .await
    {
        Ok(scripts) => response::ok(scripts),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
}

/// 保存脚本并返回脚本 ID。
pub async fn handle_script_create(
    Extension(user_info): Extension<UserInfo>,
    source: String,
) -> Response {
    return match script::create(&user_info.session_id, &source).await {
        Ok(script) => response::ok(json!({"id": script.id})),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
}
