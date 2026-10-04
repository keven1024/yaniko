use crate::middleware::{cookie_middleware, ipinfo_middleware, logger_middleware};
use axum::{Json, http::StatusCode, response::IntoResponse};
use axum::{Router, extract::Request, middleware, response::Response};
use serde_json::json;
use std::convert::Infallible;
use tower::Service;
use tower_http::catch_panic::CatchPanicLayer;

pub fn with_middleware(
    r: Router,
) -> impl Service<Request, Response = Response, Error = Infallible, Future: Send> + Clone {
    r.layer(middleware::from_fn(logger_middleware))
        .layer(middleware::from_fn(cookie_middleware))
        .layer(middleware::from_fn(ipinfo_middleware))
        // .layer(middleware::from_fn(path_rewrite_middleware))
        .layer(CatchPanicLayer::custom(
            |panic: Box<dyn std::any::Any + Send>| {
                let msg = match (panic.downcast_ref::<&str>(), panic.downcast_ref::<String>()) {
                    (Some(s), _) => (*s).to_owned(),
                    (_, Some(s)) => s.clone(),
                    _ => "unknow panic".to_owned(),
                };
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({
                        "success": false,
                        "msg": msg,
                    })),
                )
                    .into_response()
            },
        ))
}
