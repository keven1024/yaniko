use axum::{
    Extension, Json,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use garde::Validate;
use sea_orm::{ColumnTrait, Condition, entity::prelude::DateTimeUtc};
use serde::Deserialize;
use serde_json::json;

use crate::{
    middleware::cookie::UserInfo,
    repo::request_log,
    schema::request_log::{Column, Protocol as DbProtocol},
};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Protocol {
    Http,
    Sse,
    #[serde(rename = "websocket")]
    WebSocket,
    Grpc,
}

#[derive(Deserialize, Validate)]
pub struct ListQuery {
    #[garde(skip)]
    offset: Option<u64>,
    #[garde(range(max = 1000))]
    limit: Option<u64>,
    #[garde(length(max = 32))]
    method: Option<String>,
    #[garde(skip)]
    protocol: Option<Protocol>,
    #[garde(skip)]
    status: Option<u16>,
    #[garde(ip)]
    ip: Option<String>,
    #[garde(skip)]
    start_time: Option<DateTimeUtc>,
    #[garde(skip)]
    end_time: Option<DateTimeUtc>,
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
    if let Some(method) = query.method {
        condition = condition.add(Column::Method.eq(method));
    }
    if let Some(protocol) = query.protocol {
        condition = condition.add(Column::Protocol.eq(match protocol {
            Protocol::Http => DbProtocol::Http,
            Protocol::Sse => DbProtocol::Sse,
            Protocol::WebSocket => DbProtocol::WebSocket,
            Protocol::Grpc => DbProtocol::Grpc,
        }));
    }
    if let Some(status) = query.status {
        condition = condition.add(Column::Status.eq(status));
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

    match request_log::list(
        condition,
        query.offset.unwrap_or_default(),
        query.limit.filter(|limit| *limit != 0).unwrap_or(20),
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
