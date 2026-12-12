use axum::{
    Extension, Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::{middleware::cookie::UserInfo, repo::script};

/// 保存脚本并返回脚本 ID。
pub async fn handle_script(Extension(user_info): Extension<UserInfo>, source: String) -> Response {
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
