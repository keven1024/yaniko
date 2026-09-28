use crate::utils;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(default)]
pub struct Command {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub delay: u64,
}

impl Default for Command {
    fn default() -> Self {
        Self {
            status: 200,
            headers: HashMap::new(),
            body: String::new(),
            delay: 0,
        }
    }
}

pub fn parse_command(path: &str) -> Result<Command, String> {
    let mut result: Command = Command::default();

    for chunk in utils::split_unescaped(path, '/') {
        let mut parts = utils::split_unescaped(chunk, ':');
        let cmd = parts.next().ok_or("get cmd value error")?; // split 至少会返回一个元素
        let args: Vec<&str> = parts.collect();
        match cmd {
            "c" | "code" => {
                if let Some(&code) = args.first() {
                    let status = code
                        .parse::<u16>()
                        .map_err(|_| "http code must be int".to_string())?;

                    if !(200..=599).contains(&status) {
                        return Err("状态码必须在 200-599 之间".to_string());
                    }
                    result.status = status
                }
            }
            "h" | "header" => {
                let &k: &&str = args.first().ok_or("缺少 header 的 key")?;
                let &v = args.get(1).ok_or("缺少 header 的 value")?;
                if k.is_empty() || v.is_empty() {
                    return Err("header 的 key 和 value 不能为空".to_string());
                }
                result.headers.insert(k.to_string(), v.to_string());
            }
            "b" | "body" => {
                let &v = args.first().ok_or("缺少body内容")?;
                result.body = v.to_string();
            }
            "d" | "delay" => {
                let &delay = args.first().ok_or("缺少 delay 时间")?;
                result.delay = delay
                    .parse::<u64>()
                    .map_err(|_| "delay 必须是整数秒".to_string())?;
            }
            _ => {}
        }
    }
    return Ok(result);
}
