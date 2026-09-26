use config::{Config, Environment, File};
use garde::Validate;
use serde::Deserialize;

#[derive(Validate, Deserialize)]
pub struct APPConfig {
    #[garde(ip)]
    pub host: String,
    #[garde(range(min = 1))]
    pub port: u16,
    #[garde(url)]
    pub url: String,
}

pub fn get_config() -> APPConfig {
    let cfg = Config::builder()
        // config.toml / config.yaml 等
        .set_default("host", "127.0.0.1")
        .expect("invalid default host")
        .set_default("port", 5101)
        .expect("invalid default port")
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
