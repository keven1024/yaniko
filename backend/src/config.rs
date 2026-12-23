use arc_swap::ArcSwap;
use config::Config;
use garde::Validate;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Validate, Deserialize)]
pub struct DatabaseConfig {
    #[garde(url)]
    pub url: String,
}

#[derive(Validate, Deserialize)]
pub struct LogConfig {
    #[garde(range(min = 1))]
    pub expiration: Option<u32>,
}

#[derive(Validate, Deserialize)]
pub struct PrefixConfig {
    #[garde(range(min = 1))]
    pub expiration: Option<u32>,
    /// 每个 session 的未过期记录上限。
    #[garde(range(min = 1))]
    pub max: u32,
}

#[derive(Validate, Deserialize, Serialize)]
pub struct ScriptExample {
    #[garde(length(min = 1))]
    pub name: String,
    #[garde(length(min = 1))]
    pub source: String,
}

#[derive(Validate, Deserialize)]
pub struct ScriptConfig {
    #[garde(range(min = 1))]
    pub expiration: Option<u32>,
    /// 每个 session 的未过期记录上限。
    #[garde(range(min = 1))]
    pub max: u32,
    #[serde(default)]
    #[garde(dive)]
    pub examples: Vec<ScriptExample>,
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
    pub log: LogConfig,
    #[garde(dive)]
    pub prefix: PrefixConfig,
    #[garde(dive)]
    pub script: ScriptConfig,
    #[garde(range(min = 1))]
    pub max_body_size: usize,
    #[garde(length(min = 32))]
    pub token: String, // 和cookie的盐相关
}

static CONFIG: LazyLock<ArcSwap<APPConfig>> =
    LazyLock::new(|| ArcSwap::from_pointee(load_config()));

pub fn load_config() -> APPConfig {
    let builder = Config::builder()
        .set_default("host", "127.0.0.1")
        .expect("invalid default host")
        .set_default("port", 5101)
        .expect("invalid default port")
        .set_default("max_body_size", 10 * 1024 * 1024)
        .expect("invalid default max_body_size")
        // log
        .set_default("log.expiration", 3 * 86_400)
        .expect("invalid default log.expiration")
        // prefix
        .set_default("prefix.expiration", 7 * 86_400)
        .expect("invalid default prefix.expiration")
        .set_default("prefix.max", 5)
        .expect("invalid default prefix.max")
        // script
        .set_default("script.expiration", 30 * 86_400)
        .expect("invalid default script.expiration")
        .set_default("script.max", 20)
        .expect("invalid default script.max");

    #[cfg(not(test))]
    let builder = {
        if let Err(err) = dotenvy::dotenv() {
            println!("load .env err:{err}");
        }
        builder
            .add_source(config::File::with_name("config").required(false))
            .add_source(config::Environment::default().separator("_"))
    };

    #[cfg(test)]
    let builder = builder
        .set_default("url", "http://localhost:5101")
        .unwrap()
        .set_default("database.url", "sqlite::memory:")
        .unwrap()
        .set_default("token", "test-only-token-at-least-32-characters")
        .unwrap();

    let config = builder
        .build()
        .expect("read config error")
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
