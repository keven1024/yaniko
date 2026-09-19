use axum::{Router, ServiceExt};
use std::env;
use std::net::SocketAddr;

mod handler;
mod layer;
mod middleware;
mod route;
mod utils;

use crate::{layer::with_middleware, route::with_router};

#[tokio::main]
async fn main() {
    let app = with_middleware(with_router(Router::new()));

    let addr_env = env::var("ADDR").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port_env = env::var("PORT").unwrap_or_else(|_| "5101".to_string());
    let port: u16 = port_env.parse().expect("PORT must be a valid u16 number");

    let addr: SocketAddr = format!("{}:{}", addr_env, port)
        .parse()
        .expect("ADDR:PORT must be a valid socket address");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!(
        "Server listening on http://{}",
        listener.local_addr().unwrap()
    );
    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(utils::shutdown::shutdown_signal())
        .await
        .unwrap();
}
