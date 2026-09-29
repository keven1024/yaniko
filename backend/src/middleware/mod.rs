pub mod cookie;
pub mod language;
pub mod logger;

pub use cookie::cookie_middleware;
pub use language::language_middleware;
pub use logger::logger_middleware;

#[derive(Clone, Debug)]
pub struct UserInfo {
    pub session_id: String,
    pub locale: String,
}
