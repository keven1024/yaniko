use axum::{
    Router,
    routing::{delete, get},
};

use crate::handler;

pub fn with_router(r: Router) -> Router {
    r.route("/health", get(handler::handle_health))
        .route("/system/config", get(handler::handle_system_config))
        .route(
            "/script",
            get(handler::handle_script_list).post(handler::handle_script_create),
        )
        .route(
            "/script/{id}",
            get(handler::handle_script_detail).put(handler::handle_script_update),
        )
        .route("/log", get(handler::handle_log_list))
        .route(
            "/prefix",
            get(handler::handle_prefix_list).post(handler::handle_prefix_create),
        )
        .route("/prefix/{prefix}", delete(handler::handle_prefix_delete))
        .route("/log/{id}", get(handler::handle_log_detail))
        .route("/ws", get(handler::handle_websocket))
        .route("/ws/", get(handler::handle_websocket))
        .route("/ws/{*path}", get(handler::handle_websocket))
        .fallback(handler::handle_http)
}
