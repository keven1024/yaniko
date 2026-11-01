use axum::{
    Router,
    routing::{any, get, post},
};

use crate::handler;

pub fn with_router(r: Router) -> Router {
    return r
        .route("/health", get(handler::handle_health))
        .route("/script", post(handler::handle_script))
        .route("/ws", get(handler::handle_websocket))
        .route("/ws/", get(handler::handle_websocket))
        .route("/ws/{*path}", get(handler::handle_websocket))
        .route("/{method}", any(handler::handle_http))
        .route("/{method}/", any(handler::handle_http))
        .route("/{method}/{*path}", any(handler::handle_http));
}
