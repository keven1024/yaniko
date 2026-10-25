use ::redis::{Client, ErrorKind, RedisError, RedisResult, aio::MultiplexedConnection};
use tokio::sync::OnceCell;

/// Redis 的全局异步连接。
///
/// 第一次调用 [`init_redis`] 时建立连接，后续调用会复用同一个底层
/// Redis 连接。
static REDIS: OnceCell<MultiplexedConnection> = OnceCell::const_new();

/// 初始化 Redis 连接。
///
/// `url` 只会在第一次调用时用于建立连接；如果第一次连接失败，下一次
/// 调用仍然会尝试重新连接。
pub async fn init_redis(url: &str) -> RedisResult<()> {
    REDIS
        .get_or_try_init(|| async move {
            let client = Client::open(url.to_owned())?;
            client.get_multiplexed_async_connection().await
        })
        .await?;

    Ok(())
}

/// 获取已经初始化的 Redis 连接。
///
/// 这个函数不会建立连接。需要先调用 [`init_redis`]，否则返回错误。
pub fn get_redis() -> RedisResult<MultiplexedConnection> {
    REDIS.get().cloned().ok_or_else(|| {
        RedisError::from((
            ErrorKind::InvalidClientConfig,
            "redis has not been initialized",
        ))
    })
}
