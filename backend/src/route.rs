use axum::{
    Router,
    routing::{get, post},
};

use crate::handler;

pub fn with_router(r: Router) -> Router {
    return r
        .route("/health", get(handler::handle_health))
        .route("/script", post(handler::handle_script))
        .route("/ws", get(handler::handle_websocket))
        .route("/ws/", get(handler::handle_websocket))
        .route("/ws/{*path}", get(handler::handle_websocket))
        .fallback(handler::handle_http);
}
