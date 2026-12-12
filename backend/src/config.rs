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
        .add_source(File::with_name("config").required(false))
        // 环境变量覆盖
        .add_source(Environment::default().separator("_"))
        .build()
        .expect("read config error");
    let config = cfg
        .try_deserialize::<APPConfig>()
        .expect("parse config error");
    config.validate().expect("valid config err");
    return config;
}

pub fn get_config() -> std::sync::Arc<APPConfig> {
    CONFIG.load_full()
}

pub fn _reload_config() {
    let new_config = load_config();
    CONFIG.store(std::sync::Arc::new(new_config));
}
