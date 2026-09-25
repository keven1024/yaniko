use axum::{
    extract::Request,
    http::{StatusCode, Uri},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn path_rewrite_middleware(mut request: Request, next: Next) -> Response {
    // println!("before: {}", request.uri());
    let request_url = request.uri().to_string().to_ascii_lowercase();
    let uri = match request_url.parse::<Uri>() {
        Ok(uri) => uri,
        Err(_) => {
            return (StatusCode::BAD_REQUEST, "Invalid URI").into_response();
        }
    };
    *request.uri_mut() = uri;

    // let rewritten_uri = request.uri().clone();
    let response = next.run(request).await;
    // println!("after: {}", rewritten_uri);

    return response;
}
