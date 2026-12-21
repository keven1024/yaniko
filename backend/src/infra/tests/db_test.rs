use std::panic::AssertUnwindSafe;

use futures_lite::FutureExt;
use sea_orm::{ConnectionTrait, Database, DbErr};

use crate::infra::with_tx;

#[tokio::test]
async fn with_tx_rolls_back_errors_and_panics() {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    db.execute_unprepared("CREATE TABLE items (id INTEGER PRIMARY KEY)")
        .await
        .unwrap();
    for panic in [false, true] {
        let result = AssertUnwindSafe(with_tx(&db, async |txn| {
            txn.execute_unprepared("INSERT INTO items VALUES (1)")
                .await?;
            if panic {
                panic!("abort transaction");
            }
            Err::<(), _>(DbErr::Custom("abort".into()))
        }))
        .catch_unwind()
        .await;
        if panic {
            assert!(result.is_err());
        } else {
            assert!(matches!(result, Ok(Err(DbErr::Custom(_)))));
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
