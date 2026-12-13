use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::{Value, json};

pub fn wrap(success: bool, msg: Option<&str>, data: impl Serialize) -> Value {
    let mut body = json!({ "success": success });
    if success {
        body["data"] = json!(data);
    }
    if let Some(msg) = msg {
        body["msg"] = json!(msg);
    }
    return body;
}

pub fn ok(data: impl Serialize) -> Response {
    return Json(wrap(true, None, data)).into_response();
}

pub fn error(status: StatusCode, msg: impl ToString) -> Response {
    return (status, Json(wrap(false, Some(&msg.to_string()), ()))).into_response();
}
