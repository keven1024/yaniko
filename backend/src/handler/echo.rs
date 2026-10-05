use std::time::Duration;

use axum::http::request::Parts;
use humantime::format_duration;
use serde_json::{Value, json};

use crate::{config::get_config, handler, utils};

pub fn get_echo_data(parts: &Parts, ip: &str, duration: Duration) -> Value {
    let cfg = get_config();
    let Parts {
        method,
        uri,
        headers,
        ..
    } = parts;
    json!({
        "method": method.to_string(),
        "url": format!(
            "{}{}",
            cfg.url.trim_end_matches('/').to_string(),
            uri.path_and_query()
                .map(|value| value.as_str())
                .unwrap_or("")
        ),
        "path": uri.path().to_string(),
        "params": handler::parse_params(uri.query().unwrap_or_default()),
        "headers": handler::parse_headers(&headers),
        "ip": utils::get_ip_info(ip).unwrap_or(serde_json::Value::Null),
        "duration": get_fmt_duration(duration)
    })
}

pub fn get_fmt_duration(duration: Duration) -> String {
    format_duration(duration).to_string()
}
