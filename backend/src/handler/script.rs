use super::response;
use axum::{
    Extension, Json,
    extract::{Path, Query},
    http::StatusCode,
    response::Response,
};
use sea_orm::{ColumnTrait, Condition};
use serde::Deserialize;
use serde_json::json;

use crate::{
    domain::script::Model, middleware::cookie::UserInfo, repo::script, schema::script::Column,
};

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

#[derive(Deserialize)]
pub struct ScriptBody {
    name: Option<String>,
    source: String,
}

/// 保存脚本并返回脚本 ID。
pub async fn handle_script_create(
    Extension(user_info): Extension<UserInfo>,
    Json(ScriptBody { name, source }): Json<ScriptBody>,
) -> Response {
    return match script::create(&user_info.session_id, name, &source).await {
        Ok(script) => response::ok(json!({"id": script.id})),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
}

pub async fn handle_script_detail(
    Extension(user): Extension<UserInfo>,
    Path(id): Path<String>,
) -> Response {
    match script::get_by_id(&id).await {
        Ok(Some(script)) if script.session_id == user.session_id => response::ok(script),
        Ok(_) => response::error(StatusCode::NOT_FOUND, "Script not found"),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    }
}

pub async fn handle_script_update(
    Extension(user): Extension<UserInfo>,
    Path(id): Path<String>,
    Json(ScriptBody { name, source }): Json<ScriptBody>,
) -> Response {
    let model = Model {
        id: id.clone(),
        name,
        source,
        ..Default::default()
    };
    match script::update(
        model,
        Condition::all().add(Column::SessionId.eq(user.session_id)),
    )
    .await
    {
        Ok(true) => response::ok(json!({ "id": id })),
        Ok(false) => response::error(StatusCode::NOT_FOUND, "Script not found"),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    }
}
