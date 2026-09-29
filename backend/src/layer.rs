use crate::middleware::{cookie_middleware, language_middleware, logger_middleware};
use axum::{extract::Request, middleware, response::Response, Router};
use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;
use std::convert::Infallible;
use tower::Service;
use tower_http::catch_panic::CatchPanicLayer;

pub fn with_middleware(
    r: Router,
) -> impl Service<Request, Response = Response, Error = Infallible, Future: Send> + Clone {
    r.layer(middleware::from_fn(logger_middleware))
        .layer(middleware::from_fn(cookie_middleware))
        .layer(middleware::from_fn(language_middleware))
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
