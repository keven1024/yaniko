use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(default)]
pub struct Command {
    pub status: u16,
    pub headers: HashMap<String, String>,
}

impl Default for Command {
    fn default() -> Self {
        Self {
            status: 200,
            headers: HashMap::new(),
        }
    }
}

pub fn parse_command(path: &str) -> Result<Command, String> {
    let mut result: Command = Command::default();

    for chunk in path.split("/") {
        let mut parts = chunk.split(':');
        let cmd = parts.next().unwrap(); // split 至少会返回一个元素
        let args: Vec<&str> = parts.collect();
        match cmd {
            "c" | "code" => {
                if let Some(&code) = args.first() {
                    let status = code.parse::<u16>().expect("状态码必须是整数");

                    if !(100..=599).contains(&status) {
                        return Err("状态码必须在 100-599 之间".to_string());
                    }
                    result.status = status
                }
            }
            "h" | "header" => {
                let &k: &&str = args.first().ok_or("缺少 header 的 key")?;
                let &v = args.get(1).ok_or("缺少 header 的 value")?;
                result.headers.insert(k.to_string(), v.to_string());
            }
            _ => {}
        }
    }
    return Ok(result);
}
