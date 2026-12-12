use std::error::Error;

use sea_orm::{Database, DatabaseConnection};
use tokio::sync::OnceCell;

static DB: OnceCell<DatabaseConnection> = OnceCell::const_new();

pub async fn init_db(url: &str) -> Result<(), Box<dyn Error>> {
    let db = Database::connect(url).await.map_err(|e| e.to_string())?;
    // 将数据库架构与实体定义同步
    db.get_schema_registry("backend::schema::*")
        .sync(&db)
        .await?;
    DB.set(db).map_err(|_| "database already initialized")?;
    Ok(())
}

pub fn get_db() -> Result<DatabaseConnection, Box<dyn Error + Send + Sync>> {
    DB.get()
        .cloned()
        .ok_or_else(|| "database has not been initialized".into())
}
