use chrono::Local;
use cron::Schedule;
use sea_orm::{ColumnTrait, Condition};
use tokio::time::sleep;

use crate::{
    config::get_config,
    infra::{DB, DbResult, get_db},
    repo::{PrefixRepo, RequestLogRepo, ScriptRepo},
    schema::{prefix, request_log, script},
    utils,
};

/// 每天凌晨三点执行过期记录清理。
pub const CLEANUP_CRON: &str = "0 0 3 * * *";

pub fn init_cleanup() {
    let schedule: Schedule = CLEANUP_CRON.parse().unwrap();
    let shutdown = utils::get_shutdown().clone();
    let task = shutdown.tasks.token();
    tokio::spawn(async move {
        let _task = task;
        loop {
            let now = Local::now();
            let delay = (schedule.after(&now).next().unwrap() - now)
                .to_std()
                .unwrap();
            tokio::select! {
                _ = sleep(delay) => {}
                _ = shutdown.token.cancelled() => break,
            }
            if let Err(error) = cleanup_expired(get_db()).await {
                tracing::error!(%error, "failed to clean expired records");
            }
        }
    });
}

/// 清理过期的脚本、前缀、请求日志，关联交互记录由数据库级联删除。
pub async fn cleanup_expired(db: &DB) -> DbResult<(u64, u64, u64)> {
    let config = get_config();
    let now_ms = chrono::Utc::now().timestamp_millis();
    let scripts = match expired(script::Column::CreatedAt, config.script.expiration, now_ms) {
        Some(condition) => ScriptRepo::new(db).delete_many(condition).await?,
        None => 0,
    };
    let prefixes = match expired(prefix::Column::CreatedAt, config.prefix.expiration, now_ms) {
        Some(condition) => PrefixRepo::new(db).delete_many(condition).await?,
        None => 0,
    };
    let logs = match expired(
        request_log::Column::CreatedAt,
        config.log.expiration,
        now_ms,
    ) {
        Some(condition) => RequestLogRepo::new(db).delete_many(condition).await?,
        None => 0,
    };
    tracing::info!(scripts, prefixes, logs, "expired records cleaned");
    Ok((scripts, prefixes, logs))
}

fn expired(created_at: impl ColumnTrait, seconds: Option<u32>, now_ms: i64) -> Option<Condition> {
    seconds.map(|ttl| Condition::all().add(created_at.lte(now_ms - i64::from(ttl) * 1000)))
}
