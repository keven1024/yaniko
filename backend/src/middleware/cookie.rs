use crate::utils;
use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

const COOKIE_SESSION: &str = "yaniko_session";
#[derive(Clone, Debug)]
pub struct UserInfo {
    pub session_id: String,
}

pub async fn cookie_middleware(mut request: Request, next: Next) -> Response {
    let mut jar = CookieJar::from_headers(request.headers());
    let session_id = jar
        .get(COOKIE_SESSION)
        .map(|cookie| cookie.value().to_owned())
        .and_then(|value| utils::sess_verify(&value).ok());
    let (session_id, should_set_cookie) = match session_id {
        Some(session_id) => (session_id, false),
        None => (nanoid::nanoid!(), true),
    };

    request.extensions_mut().insert(UserInfo {
        session_id: session_id.clone(),
    });

    if should_set_cookie {
        let value = format!("{}.{}", session_id, utils::sess_sign(&session_id).unwrap());
        let cookie = Cookie::build((COOKIE_SESSION, value))
            .path("/")
            .http_only(true)
            .same_site(SameSite::Lax)
            // HTTPS 生产环境应开启；本地 HTTP 调试时保持关闭。
            // .secure(true)
            .build();
        jar = jar.add(cookie);
    }

    let response = next.run(request).await.into_response();
    (jar, response).into_response()
}
