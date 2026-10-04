use axum::{
    extract::{ConnectInfo, Request},
    middleware::Next,
    response::Response,
};
use serde::Serialize;
use std::{
    net::{IpAddr, SocketAddr},
    str::FromStr,
};

/// 客户端 IP 信息。
#[derive(Clone, Debug, Serialize)]
pub struct IPInfo {
    pub ip: String,
}

/// 从请求中读取客户端 IP，并写入 request extensions。
///
/// CDN/反向代理场景下优先读取代理写入的真实 IP Header，
/// 没有 Header 时回退到 TCP 连接地址。
pub async fn ipinfo_middleware(mut request: Request, next: Next) -> Response {
    let ip = client_ip(&request);

    request.extensions_mut().insert(IPInfo { ip });

    next.run(request).await
}

fn client_ip(request: &Request) -> String {
    // Cloudflare 常用 Header；其余 Header 用于兼容其他 CDN/反向代理。
    for header_name in [
        "cf-connecting-ip",
        "true-client-ip",
        "x-real-ip",
        "x-forwarded-for",
    ] {
        if let Some(value) = request.headers().get(header_name)
            && let Ok(value) = value.to_str()
            && let Some(ip) = parse_ip(value.split(',').next().unwrap_or_default())
        {
            return ip;
        }
    }

    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip().to_string())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn parse_ip(value: &str) -> Option<String> {
    IpAddr::from_str(value.trim()).ok().map(|ip| ip.to_string())
}
