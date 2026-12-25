use crate::config::IpConfig;
use axum::extract::{ConnectInfo, Request};
use maxminddb::{Reader, geoip2};
use serde_json::{Value, json};
use std::{
    error::Error,
    net::{IpAddr, SocketAddr},
};

static GEOIP_DB: &[u8] = include_bytes!("../../assets/GeoLite2-City.mmdb");
// static ASN_DB: &[u8] = include_bytes!("../../assets/GeoLite2-ASN.mmdb");

pub fn get_ip_info(ip: &str) -> Result<Value, Box<dyn Error>> {
    let addr = ip.parse::<IpAddr>()?;
    get_ip_info_from_source(GEOIP_DB, addr)
}

fn get_ip_info_from_source(source: &[u8], addr: IpAddr) -> Result<Value, Box<dyn Error>> {
    let reader = Reader::from_source(source)?;
    let result = reader.lookup(addr)?;

    if !result.has_data() {
        return Err("not found".into());
    }
    let city = &result.decode::<geoip2::City>()?.unwrap_or_default();

    Ok(json!({
        "ip_addr":addr.to_string(),
        "continent": city.continent.code,
        "country": city.country.iso_code,
        "location": city.location,
        "city": city.city.names.english,
    }))
}

/// 仅当直连地址可信时，按配置顺序从请求头读取客户端 IP。
pub(crate) fn client_ip(request: &Request, config: &IpConfig) -> String {
    let Some(peer) = request.extensions().get::<ConnectInfo<SocketAddr>>() else {
        return "unknown".to_owned();
    };
    let peer = peer.ip().to_canonical();
    if !config.trusted_sources.iter().any(|net| net.contains(peer)) {
        return peer.to_string();
    }

    config
        .client_headers
        .iter()
        .find_map(|name| {
            request
                .headers()
                .get(name)?
                .to_str()
                .ok()?
                .trim()
                .parse::<IpAddr>()
                .ok()
        })
        .unwrap_or(peer)
        .to_string()
}
