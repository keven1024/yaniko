use crate::{
    config::{IpConfig, get_config},
    utils::client_ip,
};
use axum::extract::{ConnectInfo, Request};
use std::net::SocketAddr;

fn request(peer: &str) -> Request {
    Request::builder()
        .extension(ConnectInfo(SocketAddr::new(peer.parse().unwrap(), 443)))
        .header("CF-Connecting-IP", "192.168.1.2")
        .header("X-Real-IP", "8.8.8.8")
        .body(Default::default())
        .unwrap()
}

// 默认信任 Docker 和 Cloudflare 的直连地址，允许客户端为私网 IP。
#[test]
fn trusts_default_sources() {
    for peer in [
        "172.17.0.1",
        "::ffff:172.17.0.1",
        "173.245.48.1",
        "2606:4700::1",
    ] {
        assert_eq!(client_ip(&request(peer), &get_config().ip), "192.168.1.2");
    }
}

// 超出可信网段或缺少连接信息时，忽略伪造的客户端请求头。
#[test]
fn ignores_untrusted_headers() {
    let mut req = request("172.17.1.0");
    assert_eq!(client_ip(&req, &get_config().ip), "172.17.1.0");
    req.extensions_mut().remove::<ConnectInfo<SocketAddr>>();
    assert_eq!(client_ip(&req, &get_config().ip), "unknown");
}

// 默认头无效或缺失时回退到直连地址，不读取未配置的 X-Real-IP。
#[test]
fn falls_back_to_peer() {
    let mut req = request("172.17.0.1");
    req.headers_mut()
        .insert("CF-Connecting-IP", "invalid".parse().unwrap());
    assert_eq!(client_ip(&req, &get_config().ip), "172.17.0.1");
    req.headers_mut().remove("CF-Connecting-IP");
    assert_eq!(client_ip(&req, &get_config().ip), "172.17.0.1");
}

// 自定义网段替换默认值，请求头按配置顺序取第一个有效地址。
#[test]
fn respects_custom_sources_and_header_order() {
    let config: IpConfig = serde_json::from_value(serde_json::json!({
        "trusted_sources": "10.0.0.0/8",
        "client_headers": "X-Missing X-Real-IP CF-Connecting-IP"
    }))
    .unwrap();
    assert_eq!(client_ip(&request("10.0.0.1"), &config), "8.8.8.8");
    assert_eq!(client_ip(&request("172.17.0.1"), &config), "172.17.0.1");
}
