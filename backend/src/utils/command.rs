use crate::utils;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(default)]
pub struct Command {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<String>,
    pub delay: Vec<f64>,
    pub stream: Option<String>,
}

impl Default for Command {
    fn default() -> Self {
        Self {
            status: 200,
            headers: HashMap::new(),
            body: Vec::new(),
            delay: Vec::new(),
            stream: None,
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
                if args.is_empty() {
                    return Err("body 缺少值".to_string());
                }
                result.body = args.into_iter().map(str::to_owned).collect()
            }
            "d" | "delay" => {
                if args.is_empty() {
                    return Err("delay 缺少值".to_string());
                }
                result.delay = args
                    .into_iter()
                    .map(|value| {
                        let mut delay = value
                            .parse::<f64>()
                            .map_err(|_| "delay 必须是数字".to_string())?;

                        if !delay.is_finite() || delay < 0.0 {
                            return Err("delay 必须是非负的有限数字".to_string());
                        }
                        delay = (delay * 10.0).round() / 10.0;

                        Ok(delay)
                    })
                    .collect::<Result<Vec<f64>, String>>()?;
            }
            "sse" => {
                result.stream = Some("sse".to_string());
            }
            "stream" => {
                result.stream = Some("stream".to_string());
            }
            _ => {}
        }
    }
    return Ok(result);
}
