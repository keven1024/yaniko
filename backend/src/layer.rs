use crate::middleware::path::path_rewrite_middleware;
use axum::{extract::Request, middleware, response::Response, Router};
use std::convert::Infallible;
use tower::{Layer, Service};

pub fn with_middleware(
    r: Router,
) -> impl Service<Request, Response = Response, Error = Infallible, Future: Send> + Clone {
    return middleware::from_fn(path_rewrite_middleware).layer(r);
}
