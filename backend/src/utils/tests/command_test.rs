use crate::utils::command::parse_http_command;

#[tokio::test]
async fn happy_path() {
    for path in [
        "/c:201/h:content-type:application-json/test/h:x-key:value/b:hello/d:1",
        "/code:201/header:content-type:application-json/header:x-key:value/body:hello/delay:2",
    ] {
        let command = parse_http_command(path).await.unwrap();
        assert_eq!(command.status, 201);
        assert_eq!(command.headers.len(), 2);
        assert_eq!(command.headers["content-type"], "application-json");
        assert_eq!(command.headers["x-key"], "value");
        assert_eq!(command.body, vec!["hello".to_string()]);
        assert!(command.delay.iter().any(|&value| value > 0.0));
    }
}

// 转义测试：验证 header 中的转义冒号、斜杠和双反斜杠。
#[tokio::test]
async fn handles_escaped_delimiters_and_backslashes() {
    let command = parse_http_command(r"/h:x\:key:https\:\/\/example.com/h:key:value\\/c:201")
        .await
        .unwrap();
    assert_eq!(command.status, 201);
    assert_eq!(command.headers.len(), 2);
    assert_eq!(command.headers[r"x:key"], r"https://example.com");
    assert_eq!(command.headers["key"], r"value\");
}

#[tokio::test]
async fn parses_json_bodies() {
    let array_command = parse_http_command(r"/b:[1,2]").await.unwrap();
    assert_eq!(array_command.body, vec!["[1,2]".to_string()]);

    let object_command = parse_http_command(r#"/b:{"a"\:1}"#).await.unwrap();

    assert_eq!(object_command.body, vec![r#"{"a":1}"#.to_string()]);
}
