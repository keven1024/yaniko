use axum::Router;
use std::net::SocketAddr;
use tracing::info;

mod config;
mod domain;
mod handler;
mod infra;
mod layer;
mod middleware;
mod repo;
mod route;
mod schema;
mod service;
mod utils;

use crate::{
    config::get_config,
    layer::with_middleware,
    route::{register_front, with_router},
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cfg = get_config();

    infra::init_db(&cfg.database.url)
        .await
        .expect("database connect error");

    service::script::init_script();
    service::cleanup::init_cleanup();

    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port)
        .parse()
        .expect("parse addr error");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    info!(
        "Server listening on http://{}",
        listener.local_addr().unwrap()
    );
    let shutdown_logs = service::init_log_queue();

    let app = register_front(Router::new());
    let api = with_middleware(with_router(Router::new()));
    let app = app.fallback_service(api);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(utils::shutdown_signal())
    .await
    .expect("start backend error");
    utils::get_shutdown().close_and_wait().await;
    shutdown_logs().await;
}
