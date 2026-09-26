use crate::utils::command::parse_command;

#[test]
fn happy_path() {
    for path in [
        "/c:201/h:content-type:application-json/h:x-key:value",
        "/code:201/header:content-type:application-json/header:x-key:value",
    ] {
        let command = parse_command(path).unwrap();
        assert_eq!(command.status, 201);
        assert_eq!(command.headers.len(), 2);
        assert_eq!(command.headers["content-type"], "application-json");
        assert_eq!(command.headers["x-key"], "value");
    }
}

// 转义测试：验证 header 中的转义冒号、斜杠和双反斜杠。
#[test]
fn handles_escaped_delimiters_and_backslashes() {
    let command = parse_command(r"/h:x\:key:https\:\/\/example.com/h:key:value\\/c:201").unwrap();
    assert_eq!(command.status, 201);
    assert_eq!(command.headers.len(), 2);
    assert_eq!(command.headers[r"x\:key"], r"https\:\/\/example.com");
    assert_eq!(command.headers["key"], r"value\\");
}
