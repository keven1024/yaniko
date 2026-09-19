use std::env;
use std::net::SocketAddr;
mod handler;
mod route;
mod utils;

#[tokio::main]
async fn main() {
    let app = route::create_router();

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
    axum::serve(listener, app)
        .with_graceful_shutdown(utils::shutdown::shutdown_signal())
        .await
        .unwrap();
}
