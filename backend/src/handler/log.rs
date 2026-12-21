use super::response;
use axum::{Extension, extract::Path, http::StatusCode, response::Response};
use axum_extra::extract::Query;
use garde::Validate;
use sea_orm::{
    ColumnTrait, Condition, ExprTrait, Order,
    sea_query::{Alias, Expr, Func, LikeExpr},
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    infra::get_db,
    middleware::cookie::UserInfo,
    repo::{PrefixRepo, RequestLogRepo},
    schema::{prefix::Column as PrefixColumn, request_log::Column},
};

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
    #[serde(default)]
    #[garde(inner(pattern(r"^(session|[A-Za-z0-9_-]{10})$")))]
    source: Vec<String>,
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

fn split_sources(mut sources: Vec<String>) -> (bool, Vec<String>) {
    let session = sources.iter().any(|source| source == "session");
    sources.retain(|source| source != "session");
    sources.sort_unstable();
    sources.dedup();
    (session, sources)
}

pub async fn handle_log_list(
    Extension(user_info): Extension<UserInfo>,
    Query(query): Query<ListQuery>,
) -> Response {
    let prefix_repo = PrefixRepo::new(get_db());
    let log_repo = RequestLogRepo::new(get_db());

    if let Err(error) = query.validate() {
        return response::error(StatusCode::BAD_REQUEST, error);
    }

    let (session, prefixes) = split_sources(query.source);
    if !prefixes.is_empty() {
        match prefix_repo
            .list(
                Condition::all()
                    .add(PrefixColumn::SessionId.eq(&user_info.session_id))
                    .add(PrefixColumn::Prefix.is_in(prefixes.iter().cloned())),
                0,
                prefixes.len() as u64,
            )
            .await
        {
            Ok(owned) if owned.len() != prefixes.len() => {
                return response::error(StatusCode::FORBIDDEN, "Invalid or inaccessible prefix");
            }
            Ok(_) => {}
            Err(error) => return response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
        }
    }

    let mut condition = match log_repo.scope(&user_info.session_id, session, prefixes) {
        Ok(scope) => Condition::all().add(scope),
        Err(error) => return response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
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
    return match log_repo
        .list(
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
        Ok((logs, total)) => response::ok(json!({
            "data": logs,
            "page": { "total": total, "offset": offset, "limit": limit },
        })),
        Err(error) => response::error(StatusCode::INTERNAL_SERVER_ERROR, error),
    };
}

pub async fn handle_log_detail(Path(id): Path<String>) -> Response {
    let log_repo = RequestLogRepo::new(get_db());

    let Ok(id) = Uuid::parse_str(&id) else {
        return response::error(StatusCode::BAD_REQUEST, "Invalid log ID");
    };

    // UUID v4 有 122 位随机数，两个独立 ID 的碰撞概率为 2^-122。
    // 有 N 条有效日志时，随机猜一次命中任意一条的概率为 N / 2^122。
    // 详情不校验会话，持有 yaniko-request-id 即可读取有效期内的日志。
    match log_repo.get_by_id(id).await {
        Ok(Some(log)) => response::ok(log),
        Ok(None) => response::error(StatusCode::NOT_FOUND, "Log not found"),
        Err(error) => {
            tracing::error!(%error, %id, "failed to get request log");
            response::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to get request log",
            )
        }
    }
}
