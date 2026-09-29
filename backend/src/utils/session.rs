use crate::config::get_config;
use hmac::{Hmac, Mac};
use sha2::Sha256;
type HmacSha256 = Hmac<Sha256>;

pub fn sess_sign(value: &str) -> String {
    let cfg = get_config();
    let mut mac =
        HmacSha256::new_from_slice(cfg.token.as_bytes()).expect("HMAC accepts a key of any length");
    mac.update(value.as_bytes());

    // 十六进制只使用 Cookie 安全字符，避免额外的编码问题。
    hex::encode(mac.finalize().into_bytes())
}

pub fn sess_verify(signed_value: &str) -> Option<String> {
    let (value, signature) = signed_value.split_once('.')?;
    let signature = hex::decode(signature).ok()?;

    let cfg = get_config();
    let mut mac = HmacSha256::new_from_slice(cfg.token.as_bytes()).ok()?;
    mac.update(value.as_bytes());
    mac.verify_slice(&signature).ok()?;

    Some(value.to_owned())
}
