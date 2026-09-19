use axum::{
    routing::{any, get},
    Router,
};

use crate::handler::{echo, health};

pub fn create_router() -> Router {
    Router::new()
        // 健康检查
        .route("/health", get(health::health))
}
