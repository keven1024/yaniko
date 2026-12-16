use arc_swap::ArcSwap;
use config::{Config, Environment, File};
use dotenvy::dotenv;
use garde::Validate;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Validate, Deserialize)]
pub struct DatabaseConfig {
    #[garde(url)]
    pub url: String,
}

/// 各类数据的保留时长（秒），默认分别为 1 天、7 天和 30 天。
#[derive(Validate, Deserialize)]
pub struct ExpirationConfig {
    #[garde(range(min = 1))]
    pub log: Option<u32>,
    #[garde(range(min = 1))]
    pub prefix: Option<u32>,
    #[garde(range(min = 1))]
    pub script: Option<u32>,
}

#[derive(Validate, Deserialize)]
pub struct APPConfig {
    #[garde(ip)]
    pub host: String,
    #[garde(range(min = 1))]
    pub port: u16,
    #[garde(url)]
    pub url: String,
    #[garde(dive)]
    pub database: DatabaseConfig,
    #[garde(dive)]
    pub expiration: ExpirationConfig,
    #[garde(range(min = 1))]
    pub max_body_size: usize,
    #[garde(length(min = 32))]
    pub token: String, // 和cookie的盐相关
}

static CONFIG: LazyLock<ArcSwap<APPConfig>> =
    LazyLock::new(|| ArcSwap::from_pointee(load_config()));

pub fn load_config() -> APPConfig {
    if let Err(err) = dotenv() {
        println!("load .env err:{err}");
    }
    let cfg = Config::builder()
        // config.toml / config.yaml 等
        .set_default("host", "127.0.0.1")
        .expect("invalid default host")
        .set_default("port", 5101)
        .expect("invalid default port")
        .set_default("max_body_size", 10 * 1024 * 1024)
        .expect("invalid default max_body_size")
        .set_default("expiration.log", 3 * 86_400)
        .expect("invalid default expiration.log")
        .set_default("expiration.prefix", 7 * 86_400)
        .expect("invalid default expiration.prefix")
        .set_default("expiration.script", 30 * 86_400)
        .expect("invalid default expiration.script")
        .add_source(File::with_name("config").required(false))
        // 环境变量覆盖
        .add_source(Environment::default().separator("_"))
        .build()
        .expect("read config error");
    let config = cfg
        .try_deserialize::<APPConfig>()
        .expect("parse config error");
    config.validate().expect("valid config err");
    config
}

pub fn get_config() -> std::sync::Arc<APPConfig> {
    CONFIG.load_full()
}

pub fn _reload_config() {
    let new_config = load_config();
    CONFIG.store(std::sync::Arc::new(new_config));
}
