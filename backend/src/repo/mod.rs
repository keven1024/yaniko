mod prefix;
mod request_interaction;
mod request_log;
mod script;
mod system;

pub use prefix::PrefixRepo;
pub use request_interaction::RequestInteractionRepo;
pub use request_log::RequestLogRepo;
pub use script::ScriptRepo;
pub use system::SystemRepo;

use sea_orm::{ColumnTrait, Condition, entity::prelude::ChronoUtc};

// 过滤过期
fn unexpired(created_at: impl ColumnTrait, seconds: Option<u32>) -> Condition {
    Condition::all().add_option(
        seconds
            .map(|ttl| created_at.gt(ChronoUtc::now().timestamp_millis() - i64::from(ttl) * 1000)),
    )
}

const BATCH_SIZE: usize = 1000;

async fn insert_many<A: sea_orm::ActiveModelTrait>(
    db: &crate::infra::DB,
    mut rows: impl ExactSizeIterator<Item = A>,
) -> crate::infra::DbResult<()> {
    use sea_orm::EntityTrait;

    if rows.len() == 0 {
        return Ok(());
    }
    db.with_tx(async move |tx| {
        while rows.len() > 0 {
            A::Entity::insert_many(rows.by_ref().take(BATCH_SIZE))
                .on_conflict_do_nothing()
                .exec_without_returning(tx)
                .await?;
        }
        Ok(())
    })
    .await
}
