use sea_orm::Database;

pub async fn init_db(url: &str) -> Result<(), String> {
    let db = &Database::connect(url).await.map_err(|e| e.to_string())?;
    // 将数据库架构与实体定义同步
    db.get_schema_registry("backend::schema::*")
        .sync(db)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}
