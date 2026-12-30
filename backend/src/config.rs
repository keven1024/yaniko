use arc_swap::ArcSwap;
use axum::http::HeaderName;
use config::Config;
use garde::Validate;
use ipnetwork::IpNetwork;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, str::FromStr, sync::LazyLock};

#[derive(Deserialize)]
pub struct IpConfig {
    #[serde(deserialize_with = "parse_list")]
    pub trusted_sources: Vec<IpNetwork>,
    #[serde(deserialize_with = "parse_list")]
    pub client_headers: Vec<HeaderName>,
}

fn parse_list<'de, D: serde::Deserializer<'de>, T: FromStr>(de: D) -> Result<Vec<T>, D::Error>
where
    T::Err: std::fmt::Display,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum List {
        Items(Vec<String>),
        Text(String),
    }

    match List::deserialize(de)? {
        List::Items(items) => items,
        List::Text(text) => text.split_whitespace().map(str::to_owned).collect(),
    }
    .into_iter()
    .map(|item| item.parse().map_err(serde::de::Error::custom))
    .collect()
}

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

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AboutConfig {
    pub content: BTreeMap<String, String>,
    pub email: String,
    pub name: String,
    pub url: String,
    pub avatar: String,
}

#[derive(Validate, Deserialize)]
pub struct APPConfig {
    #[garde(skip)]
    pub about: Option<AboutConfig>,
    #[garde(skip)]
    pub ip: IpConfig,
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
        .set_default(
            "ip.trusted_sources",
            vec![
                "172.17.0.0/24",
                "173.245.48.0/20",
                "103.21.244.0/22",
                "103.22.200.0/22",
                "103.31.4.0/22",
                "141.101.64.0/18",
                "108.162.192.0/18",
                "190.93.240.0/20",
                "188.114.96.0/20",
                "197.234.240.0/22",
                "198.41.128.0/17",
                "162.158.0.0/15",
                "104.16.0.0/13",
                "104.24.0.0/14",
                "172.64.0.0/13",
                "131.0.72.0/22",
                "2400:cb00::/32",
                "2606:4700::/32",
                "2803:f800::/32",
                "2405:b500::/32",
                "2405:8100::/32",
                "2a06:98c0::/29",
                "2c0f:f248::/32",
            ],
        )
        .expect("invalid default ip.trusted_sources")
        .set_default("ip.client_headers", "CF-Connecting-IP")
        .expect("invalid default ip.client_headers")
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
            .add_source(config::Environment::default().separator("__"))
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

// 示例配置应保留多语言 Markdown 的换行、图片、链接和空头像。
#[cfg(test)]
#[test]
fn parse_about_example() {
    let about = Config::builder()
        .add_source(config::File::from_str(
            include_str!("../config.example.yaml"),
            config::FileFormat::Yaml,
        ))
        .build()
        .unwrap()
        .get::<AboutConfig>("about")
        .unwrap();
    assert!(about.content["zh"].contains("\n\n这里有一个图片示例："));
    assert!(about.content["en"].contains("![Sample Image]("));
    assert!(about.content["en"].contains("[sample link](https://keven.fyi)"));
    assert!(about.avatar.is_empty());
}
