use axum::{extract::Request, http::header::ACCEPT_LANGUAGE, middleware::Next, response::Response};
use axum_extra::extract::CookieJar;

use crate::middleware::UserInfo;
use crate::utils;

const COOKIE_LANG: &str = "yaniko_lang";

pub async fn language_middleware(mut request: Request, next: Next) -> Response {
    let jar: CookieJar = CookieJar::from_headers(request.headers());
    let cookie_lang = jar.get(COOKIE_LANG).map(|cookie| cookie.value());
    let accept_language = request
        .headers()
        .get(ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok());

    let supported_lang: Vec<String> = rust_i18n::available_locales!()
        .iter()
        .map(|locale| locale.to_string())
        .collect();

    // Cookie 优先；Cookie 缺失或语言不支持时，才使用 Accept-Language。
    let locale: String = match (cookie_lang, accept_language) {
        (Some(lang), _) => utils::find_locale(lang, supported_lang),
        (_, Some(lang)) => utils::find_locale(lang, supported_lang),
        _ => utils::DEFAULT_LANG.to_string(),
    };

    if let Some(user_info) = request.extensions_mut().get_mut::<UserInfo>() {
        user_info.locale = locale;
    } else {
        request.extensions_mut().insert(UserInfo {
            session_id: String::new(),
            locale,
        });
    }

    next.run(request).await
}
