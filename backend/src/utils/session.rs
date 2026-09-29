use crate::config::get_config;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use sha2::Sha256;
type HmacSha256 = Hmac<Sha256>;

pub fn sess_sign(value: &str) -> String {
    let cfg = get_config();
    let mut mac =
        HmacSha256::new_from_slice(cfg.token.as_bytes()).expect("HMAC accepts a key of any length");
    mac.update(value.as_bytes());

    // URL-safe Base64 不包含 Cookie 中容易引起解析问题的字符，且比十六进制更短。
    URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
}

pub fn sess_verify(signed_value: &str) -> Option<String> {
    let (value, signature) = signed_value.split_once('.')?;
    let signature = URL_SAFE_NO_PAD.decode(signature).ok()?;

    let cfg = get_config();
    let mut mac = HmacSha256::new_from_slice(cfg.token.as_bytes()).ok()?;
    mac.update(value.as_bytes());
    mac.verify_slice(&signature).ok()?;

    Some(value.to_owned())
}
