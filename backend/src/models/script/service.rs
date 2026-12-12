use std::error::Error;

use redis::AsyncCommands;

use crate::utils::get_redis;

use super::Script;
use super::entity::MODEL_NAME;

/// 生成 10 位脚本 ID。
pub fn get_script_id() -> String {
    nanoid::nanoid!(10)
}

/// 根据脚本 ID 获取脚本。
pub async fn get(id: &str) -> Result<Script, Box<dyn Error + Send + Sync>> {
    let mut connection = get_redis()?;
    let Some(value) = connection
        .get::<_, Option<String>>(format!("{}:{}", MODEL_NAME, id))
        .await?
    else {
        return Err("script not found".into());
    };

    Ok(serde_json::from_str(&value)?)
}

/// 保存脚本，使用脚本 ID 作为 Redis key。
pub async fn set(id: &str, value: &Script) -> Result<(), Box<dyn Error>> {
    let mut connection = get_redis()?;
    let json = serde_json::to_string(&value)?;
    let _: () = connection
        .set(format!("{}:{}", MODEL_NAME, id), json)
        .await?;

    Ok(())
}
