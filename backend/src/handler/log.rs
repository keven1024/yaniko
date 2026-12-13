use axum::{
    Extension, Json,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::extract::Query;
use garde::Validate;
use sea_orm::{
    ColumnTrait, Condition, ExprTrait, Order,
    sea_query::{Alias, Expr, Func, LikeExpr},
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{middleware::cookie::UserInfo, repo::request_log, schema::request_log::Column};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Sort {
    CreatedAt,
    Method,
    Status,
    Protocol,
}

#[derive(Deserialize, Validate)]
pub struct ListQuery {
    #[garde(skip)]
    offset: Option<u64>,
    #[garde(range(max = 1000))]
    limit: Option<u64>,
    #[serde(default)]
    #[garde(inner(length(max = 32)))]
    method: Vec<String>,
    #[serde(default)]
    #[garde(inner(pattern(r"^(http|sse|websocket|grpc)$")))]
    protocol: Vec<String>,
    #[serde(default)]
    #[garde(skip)]
    status: Vec<u16>,
    #[garde(skip)]
    search: Option<String>,
    #[garde(skip)]
    sort: Option<Sort>,
    #[garde(skip)]
    desc: Option<bool>,
    #[garde(ip)]
    ip: Option<String>,
    #[garde(skip)]
    start_time: Option<i64>,
    #[garde(skip)]
    end_time: Option<i64>,
}

pub async fn handle_log_list(
    Extension(user_info): Extension<UserInfo>,
    Query(query): Query<ListQuery>,
) -> Response {
    if let Err(error) = query.validate() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "msg": error.to_string() })),
        )
            .into_response();
    }

    let mut condition = Condition::all().add(Column::SessionId.eq(user_info.session_id));
    if !query.method.is_empty() {
        condition = condition.add(Column::Method.is_in(query.method));
    }
    if !query.protocol.is_empty() {
        condition = condition.add(Column::Protocol.is_in(query.protocol));
    }
    if !query.status.is_empty() {
        condition = condition.add(Column::Status.is_in(query.status));
    }
    if let Some(search) = query.search {
        let pattern = format!(
            "%{}%",
            search
                .to_lowercase()
                .replace('!', "!!")
                .replace('%', "!%")
                .replace('_', "!_")
        );
        let pattern = LikeExpr::new(pattern).escape('!');
        condition = condition.add(
            Condition::any()
                .add(Expr::expr(Func::lower(Expr::col(Column::Method))).like(pattern.clone()))
                .add(Expr::expr(Func::lower(Expr::col(Column::Path))).like(pattern.clone()))
                .add(
                    Expr::col(Column::Status)
                        .cast_as(Alias::new("text"))
                        .like(pattern),
                ),
        );
    }
    if let Some(ip) = query.ip {
        condition = condition.add(Column::Ip.eq(ip));
    }
    if let Some(start_time) = query.start_time {
        condition = condition.add(Column::CreatedAt.gte(start_time));
    }
    if let Some(end_time) = query.end_time {
        condition = condition.add(Column::CreatedAt.lte(end_time));
    }

    let offset = query.offset.unwrap_or_default();
    let limit = query.limit.filter(|limit| *limit != 0).unwrap_or(20);
    match request_log::list(
        condition,
        match query.sort.unwrap_or(Sort::CreatedAt) {
            Sort::CreatedAt => Column::CreatedAt,
            Sort::Method => Column::Method,
            Sort::Status => Column::Status,
            Sort::Protocol => Column::Protocol,
        },
        if query.desc.unwrap_or(true) {
            Order::Desc
        } else {
            Order::Asc
        },
        offset,
        limit,
    )
    .await
    {
        Ok((logs, total)) => Json(json!({
            "success": true,
            "data": logs,
            "page": { "total": total, "offset": offset, "limit": limit }
        }))
        .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "msg": error.to_string() })),
        )
            .into_response(),
    }
}

pub async fn handle_log_detail(
    Extension(user_info): Extension<UserInfo>,
    Path(id): Path<String>,
) -> Response {
    let Ok(id) = Uuid::parse_str(&id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"success": false, "msg": "Invalid log ID"})),
        )
            .into_response();
    };

    return match request_log::get_by_id(
        id,
        Condition::all().add(Column::SessionId.eq(user_info.session_id)),
    )
    .await
    {
        Ok(Some(log)) => Json(json!({"success": true, "data": log})).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({"success": false, "msg": "Log not found"})),
        )
            .into_response(),
        Err(error) => {
            tracing::error!(%error, %id, "failed to get request log");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"success": false, "msg": "Failed to get request log"})),
            )
                .into_response()
        }
    };
}
