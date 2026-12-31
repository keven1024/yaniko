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

use sea_orm::{ColumnTrait, Condition, EntityTrait, entity::prelude::ChronoUtc};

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

async fn insert_with_limit<A, E, M>(
    db: &crate::infra::DB,
    mut row: A,
    session_id: &str,
    session: E::Column,
    created_at: E::Column,
    expiration: Option<u32>,
    max: u32,
) -> crate::infra::DbResult<Option<M>>
where
    A: sea_orm::ActiveModelBehavior<Entity = E> + Send,
    E: EntityTrait<Model = M>,
    M: sea_orm::IntoActiveModel<A> + sea_orm::FromQueryResult + Send + Sync,
{
    use sea_orm::{ConnectionTrait, DbBackend, PaginatorTrait, QueryFilter, Statement};

    db.with_tx(async move |tx| {
        // SQLite 的 IMMEDIATE 事务已锁定写入，PostgreSQL 按表和会话串行创建。
        if tx.get_database_backend() == DbBackend::Postgres {
            tx.query_one_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))",
                [E::default().table_name().into(), session_id.into()],
            ))
            .await?;
        }
        let count = E::find()
            .filter(session.eq(session_id))
            .filter(unexpired(created_at, expiration))
            .count(tx)
            .await?;
        if count >= u64::from(max) {
            return Ok(None);
        }
        row.set(session, session_id.into());
        Ok(Some(row.insert(tx).await?))
    })
    .await
}

#[cfg(test)]
mod tests;
