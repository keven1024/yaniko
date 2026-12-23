use axum::body::Bytes;
use serde_json::json;

use crate::utils::{parse_multipart_body, parse_urlencoded_body};

// 表单解码应保留重复字段、空值和中文。
#[test]
fn parses_urlencoded_fields_and_preserves_duplicates() {
    let body = b"name=John+Doe&tag=rust&tag=web&empty=&city=%E5%8F%B0%E5%8C%97";

    assert_eq!(
        parse_urlencoded_body(body),
        json!({
            "name": "John Doe",
            "tag": ["rust", "web"],
            "empty": "",
            "city": "台北",
        })
    );
}

// 多段表单中的文本字段和纯文本文件都应解析为文本。
#[tokio::test]
async fn parses_multipart_text_fields_and_plain_text_files() {
    let boundary = "test-boundary";
    let body = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"title\"\r\n\r\n\
         hello\r\n\
         --{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"hello.txt\"\r\n\
         Content-Type: text/plain\r\n\r\n\
         file content\r\n\
         --{boundary}--\r\n"
    );
    let content_type: mime::Mime = format!("multipart/form-data; boundary={boundary}")
        .parse()
        .unwrap();

    let content = parse_multipart_body(content_type, Bytes::from(body)).await;

    assert_eq!(
        content.unwrap(),
        vec![
            json!({
                "type": "text",
                "name": "title",
                "value": "hello"
            }),
            json!({
                "type": "text",
                "name": "file",
                "value": "file content"
            }),
        ]
    );
}
