use std::error::Error;

use redis::AsyncCommands;

use crate::utils::get_redis;

use super::entity::{Entity, MODEL_NAME};

/// 根据会话 ID 获取脚本。
pub async fn get(id: &str) -> Result<Entity, Box<dyn Error>> {
    let mut connection = get_redis()?;
    let Some(value) = connection
        .get::<_, Option<String>>(format!("{}:{}", MODEL_NAME, id))
        .await?
    else {
        return Err("script not found".into());
    };

    Ok(serde_json::from_str(&value)?)
}

/// 保存脚本，使用 `session_id` 作为 Redis key，`source` 作为 value。
pub async fn set(id: &str, value: &Entity) -> Result<(), Box<dyn Error>> {
    let mut connection = get_redis()?;
    let json = serde_json::to_string(&value)?;
    let _: () = connection
        .set(format!("{}:{}", MODEL_NAME, id), json)
        .await?;

    Ok(())
}
