use axum::body::Bytes;
use serde_json::json;

use crate::utils::{parse_multipart_body, parse_urlencoded_body};

#[test]
fn parses_urlencoded_fields_and_preserves_duplicates() {
    let body = b"name=John+Doe&tag=rust&tag=web&empty=&city=%E5%8F%B0%E5%8C%97";

    assert_eq!(
        parse_urlencoded_body(body),
        json!({
            "name": ["John Doe"],
            "tag": ["rust", "web"],
            "empty": [""],
            "city": ["台北"],
        })
    );
}

#[tokio::test]
async fn parses_multipart_body_happy_path() {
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
        serde_json::Value::Array(content),
        json!([
            {
                "name": "title",
                "value": "hello"
            },
            {
                "name": "file",
                "filename": "hello.txt",
                "mime_type": "text/plain",
                "size": "0.00 MB"
            }
        ])
    );
}
