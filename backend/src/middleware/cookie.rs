use crate::middleware::UserInfo;
use crate::utils;
use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

const COOKIE_SESSION: &str = "yaniko_session";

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

    // 如果 Handler 需要使用已校验的 nanoid，可以从 request extensions 读取。
    if let Some(user_info) = request.extensions_mut().get_mut::<UserInfo>() {
        user_info.session_id = session_id.clone();
    } else {
        request.extensions_mut().insert(UserInfo {
            session_id: session_id.clone(),
            locale: utils::DEFAULT_LANG.to_string(),
        });
    }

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
