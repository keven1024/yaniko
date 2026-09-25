use crate::middleware::path::path_rewrite_middleware;
use axum::{body::Body, extract::Request, middleware, response::Response, Router};
use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;
use std::convert::Infallible;
use tower::{Layer, Service, ServiceExt};
use tower_http::catch_panic::CatchPanicLayer;

pub fn with_middleware(
    r: Router,
) -> impl Service<Request, Response = Response, Error = Infallible, Future: Send> + Clone {
    let app = middleware::from_fn(path_rewrite_middleware).layer(r);

    CatchPanicLayer::custom(|panic: Box<dyn std::any::Any + Send>| {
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
    })
    .layer(app)
    .map_response(|response| response.map(Body::new))
}
