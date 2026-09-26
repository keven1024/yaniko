use axum::{
    extract::Request,
    http::{StatusCode, Uri},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn path_rewrite_middleware(mut request: Request, next: Next) -> Response {
    // println!("before: {}", request.uri());
    let request_url = request.uri().to_string().to_ascii_lowercase();
    let uri = request_url.parse::<Uri>().expect("Invalid URI");
    *request.uri_mut() = uri;

    // let rewritten_uri = request.uri().clone();
    let response = next.run(request).await;
    // println!("after: {}", rewritten_uri);

    return response;
}
