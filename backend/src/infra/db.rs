use std::{
    error::Error,
    panic::{AssertUnwindSafe, resume_unwind},
};

use futures_lite::FutureExt;
use sea_orm::{
    Database, DatabaseConnection, DatabaseTransaction, DbErr, SqliteTransactionMode,
    TransactionOptions, TransactionTrait,
};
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

pub async fn with_tx<T>(
    db: &DatabaseConnection,
    action: impl AsyncFnOnce(&DatabaseTransaction) -> Result<T, DbErr>,
) -> Result<T, DbErr> {
    let txn = db
        .begin_with_options(TransactionOptions {
            sqlite_transaction_mode: Some(SqliteTransactionMode::Immediate),
            ..Default::default()
        })
        .await?;
    match AssertUnwindSafe(async { action(&txn).await })
        .catch_unwind()
        .await
    {
        Ok(Ok(value)) => {
            txn.commit().await?;
            Ok(value)
        }
        Ok(Err(err)) => {
            txn.rollback().await?;
            Err(err)
        }
        Err(panic) => {
            if let Err(err) = txn.rollback().await {
                tracing::error!(%err, "Failed to roll back transaction after panic");
            }
            resume_unwind(panic)
        }
    }
}
