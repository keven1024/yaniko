use config::{Config, Environment, File};
use garde::{Valid, Validate};
use serde::Deserialize;

#[derive(Validate, Deserialize)]
#[serde(default)]
pub struct APPConfig {
    #[garde(ip)]
    pub host: String,
    #[garde(skip)]
    pub port: u16,
}

impl Default for APPConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 5101,
        }
    }
}

pub fn get_config() -> APPConfig {
    let cfg = Config::builder()
        // config.toml / config.yaml 等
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
