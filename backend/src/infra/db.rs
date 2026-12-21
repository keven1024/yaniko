use std::{
    error::Error,
    panic::{AssertUnwindSafe, resume_unwind},
    sync::OnceLock,
};

use futures_lite::FutureExt;
use sea_orm::{
    Database, DatabaseConnection, DatabaseTransaction, SqliteTransactionMode, TransactionOptions,
    TransactionTrait,
};

type DbResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Default)]
pub struct DB {
    conn: OnceLock<DatabaseConnection>,
}

impl DB {
    pub fn set(&self, db: DatabaseConnection) -> DbResult<()> {
        self.conn
            .set(db)
            .map_err(|_| "database already initialized".into())
    }

    pub fn get(&self) -> DbResult<DatabaseConnection> {
        self.conn
            .get()
            .cloned()
            .ok_or_else(|| "database has not been initialized".into())
    }

    pub async fn init(&self, url: &str) -> DbResult<()> {
        let db = Database::connect(url).await?;
        db.get_schema_registry("backend::schema::*")
            .sync(&db)
            .await?;
        self.set(db)
    }

    pub async fn with_tx<T>(
        &self,
        action: impl AsyncFnOnce(&DatabaseTransaction) -> DbResult<T>,
    ) -> DbResult<T> {
        let txn = self
            .get()?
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
}

static DB_INSTANCE: DB = DB {
    conn: OnceLock::new(),
};

pub async fn init_db(url: &str) -> DbResult<()> {
    DB_INSTANCE.init(url).await
}

pub fn get_db() -> DbResult<DatabaseConnection> {
    DB_INSTANCE.get()
}

pub async fn with_tx<T>(
    action: impl AsyncFnOnce(&DatabaseTransaction) -> DbResult<T>,
) -> DbResult<T> {
    DB_INSTANCE.with_tx(action).await
}
