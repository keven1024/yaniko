use super::response;
use axum::response::Response;
use serde_json::json;

pub async fn handle_health() -> Response {
    return response::ok(json!({"status": "ok", "message": "healthy"}));
}
