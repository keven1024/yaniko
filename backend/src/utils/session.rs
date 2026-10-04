use crate::config::get_config;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
type HmacSha256 = Hmac<Sha256>;

pub fn sess_sign(value: &str) -> Result<String, String> {
    let cfg = get_config();
    let mut mac = HmacSha256::new_from_slice(cfg.token.as_bytes()).map_err(|e| e.to_string())?;
    mac.update(value.as_bytes());

    // URL-safe Base64 不包含 Cookie 中容易引起解析问题的字符，且比十六进制更短。
    Ok(URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes()))
}

pub fn sess_verify(value: &str) -> Result<String, String> {
    let (value, signature) = value.split_once('.').ok_or("invalid session value")?;
    let signature = URL_SAFE_NO_PAD
        .decode(signature)
        .map_err(|e| e.to_string())?;

    let cfg = get_config();
    let mut mac = HmacSha256::new_from_slice(cfg.token.as_bytes()).map_err(|e| e.to_string())?;
    mac.update(value.as_bytes());
    mac.verify_slice(&signature).map_err(|e| e.to_string())?;

    Ok(value.to_owned())
}
