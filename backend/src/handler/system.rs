use super::response;
use crate::config::get_config;
use axum::response::Response;
use serde_json::json;

pub async fn handle_system_config() -> Response {
    let config = get_config();
    response::ok(json!({
        "url": config.url,
        "log": { "expiration": config.log.expiration },
        "prefix": { "expiration": config.prefix.expiration, "max": config.prefix.max },
        "script": {
            "expiration": config.script.expiration,
            "max": config.script.max,
            "examples": config.script.examples,
        },
    }))
}
