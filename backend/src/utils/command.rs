pub struct Command {
    pub status: u16,
}

pub fn parse_command(path: &str) -> Result<Command, String> {
    let mut result: Command = Command { status: 200 };

    for chunk in path.split("/") {
        let mut parts = chunk.split(':');
        let cmd = parts.next().unwrap(); // split 至少会返回一个元素
        let args: Vec<&str> = parts.collect();
        match cmd {
            "c" | "code" => {
                if let Some(&code) = args.first() {
                    let status = code
                        .parse::<u16>()
                        .map_err(|_| "状态码必须是整数".to_string())?;

                    if !(100..=599).contains(&status) {
                        return Err("状态码必须在 100～599 之间".to_string());
                    }
                    result.status = status
                }
            }
            _ => {}
        }
    }
    return Ok(result);
}
