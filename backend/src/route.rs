use axum::{routing::get, Router};

use crate::handler::health;

pub fn with_router(r: Router) -> Router {
    return r.route("/health", get(health::health));
}
