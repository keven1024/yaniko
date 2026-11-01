use axum::{
    Extension, Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::{
    middleware::cookie::UserInfo,
    models::script::{Entity, service},
};

/// 保存脚本并返回脚本 ID。
pub async fn handle_script(Extension(user_info): Extension<UserInfo>, source: String) -> Response {
    let id = service::get_script_id();
    let entity = Entity {
        session_id: user_info.session_id,
        source,
    };

    match service::set(&id, &entity).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "id": id,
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
