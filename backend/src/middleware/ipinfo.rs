use crate::{config::get_config, utils::client_ip};
use axum::{extract::Request, middleware::Next, response::Response};
use serde::Serialize;

/// 客户端 IP 信息。
#[derive(Clone, Debug, Serialize)]
pub struct IPInfo {
    pub ip: String,
}

/// 从请求中读取客户端 IP，并写入 request extensions。
pub async fn ipinfo_middleware(mut request: Request, next: Next) -> Response {
    let ip = client_ip(&request, &get_config().ip);
    request.extensions_mut().insert(IPInfo { ip });
    next.run(request).await
}
