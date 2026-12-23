use std::panic::AssertUnwindSafe;

use futures_lite::FutureExt;
use sea_orm::{ConnectionTrait, Database};

use crate::infra::DB;

// 事务返回错误或发生 panic 时都应回滚写入。
#[tokio::test]
async fn with_tx_rolls_back_errors_and_panics() {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    let instance = DB::default();
    instance.set(db.clone()).unwrap();
    db.execute_unprepared("CREATE TABLE items (id INTEGER PRIMARY KEY)")
        .await
        .unwrap();
    for panic in [false, true] {
        let result = AssertUnwindSafe(instance.with_tx(async |txn| {
            txn.execute_unprepared("INSERT INTO items VALUES (1)")
                .await?;
            if panic {
                panic!("abort transaction");
            }
            Err::<(), _>("abort".into())
        }))
        .catch_unwind()
        .await;
        if panic {
            assert!(result.is_err());
        } else {
            assert_eq!(result.unwrap().unwrap_err().to_string(), "abort");
        }
        assert_eq!(
            db.execute_unprepared("DELETE FROM items")
                .await
                .unwrap()
                .rows_affected(),
            0
        );
    }
}

// 各数据库实例独立初始化，重复设置连接应失败。
#[tokio::test]
async fn db_initialization_is_once_per_instance() {
    let first = DB::default();
    let second = DB::default();
    first.init("sqlite::memory:").await.unwrap();
    assert!(second.get().is_err());
    second.init("sqlite::memory:").await.unwrap();
    assert!(first.set(second.get().unwrap()).is_err());
}
