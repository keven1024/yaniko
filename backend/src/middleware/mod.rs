pub mod cookie;
pub mod logger;

pub use cookie::cookie_middleware;
pub use logger::logger_middleware;

#[derive(Clone, Debug)]
pub struct UserInfo {
    pub session_id: String,
}
