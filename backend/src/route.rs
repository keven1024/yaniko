use axum::{
    Router,
    routing::{delete, get, get_service},
};

use tower_http::services::ServeDir;

use crate::handler;

pub fn register_front(mut app: Router) -> Router {
    if std::path::Path::new("dist/index.html").is_file() {
        let files = get_service(ServeDir::new("dist"));
        for path in ["/", "/logo.png", "/logo.webp", "/assets/{*path}"] {
            app = app.route(path, files.clone());
        }
    }
    app
}

pub fn with_router(r: Router) -> Router {
    r.route("/health", get(handler::handle_health))
        .route("/system/config", get(handler::handle_system_config))
        .route("/system/basic", get(handler::handle_system_basic))
        .route("/system/chart", get(handler::handle_system_chart))
        .route(
            "/script",
            get(handler::handle_script_list).post(handler::handle_script_create),
        )
        .route(
            "/script/{id}",
            get(handler::handle_script_detail)
                .put(handler::handle_script_update)
                .delete(handler::handle_script_delete),
        )
        .route("/log", get(handler::handle_log_list))
        .route(
            "/prefix",
            get(handler::handle_prefix_list).post(handler::handle_prefix_create),
        )
        .route("/prefix/{prefix}", delete(handler::handle_prefix_delete))
        .route("/log/{id}", get(handler::handle_log_detail))
        .fallback(handler::handle_http)
}
