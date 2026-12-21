use super::response;
use axum::{
    Extension,
    extract::{Path, Query},
    http::StatusCode,
    response::Response,
};
use sea_orm::{ColumnTrait, Condition};
use serde::Deserialize;

use crate::{
    infra::get_db, middleware::cookie::UserInfo, repo::PrefixRepo, schema::prefix::Column,
};

#[derive(Deserialize)]
pub struct ListQuery {
    offset: Option<u64>,
    limit: Option<u64>,
}

pub async fn handle_prefix_list(
    Extension(user_info): Extension<UserInfo>,
    Query(query): Query<ListQuery>,
) -> Response {
    let prefix_repo = PrefixRepo::new(get_db());

    return match prefix_repo
        .list(
            Condition::all().add(Column::SessionId.eq(user_info.session_id)),
            query.offset.unwrap_or_default(),
            query.limit.filter(|limit| *limit != 0).unwrap_or(20),
        )
        .await
    {
        Ok(prefixes) => response::ok(prefixes),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
}

/// 为当前 session 创建一个前缀。
pub async fn handle_prefix_create(Extension(user_info): Extension<UserInfo>) -> Response {
    let prefix_repo = PrefixRepo::new(get_db());

    return match prefix_repo.create(&user_info.session_id).await {
        Ok(None) => response::error(
            StatusCode::CONFLICT,
            "Prefix limit reached for this session",
        ),
        Ok(Some(prefix)) => response::ok(prefix),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
}

pub async fn handle_prefix_delete(
    Extension(user_info): Extension<UserInfo>,
    Path(prefix): Path<String>,
) -> Response {
    let prefix_repo = PrefixRepo::new(get_db());

    match prefix_repo
        .delete(
            prefix,
            Condition::all().add(Column::SessionId.eq(user_info.session_id)),
        )
        .await
    {
        Ok(true) => response::ok(()),
        Ok(false) => response::error(StatusCode::NOT_FOUND, "Prefix not found"),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    }
}
