use crate::infra::{DB, DbResult};

use sea_orm::entity::prelude::Uuid;
use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, DbBackend, EntityTrait, ExprTrait, Order,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
    sea_query::{BinOper, Expr, Func, IntoIden, LikeExpr, Query, TableRef},
};

use crate::{
    config::get_config,
    domain::request_log::Model,
    schema::{
        request_interaction,
        request_log::{
            self,
            Column::{Duration, Id, Outcome, Payload, Protocol, Status},
        },
    },
    utils::{non_default, timestamp_or_now, uuid_or_new},
};

#[derive(Clone, Copy)]
pub struct RequestLogRepo<'a> {
    conn: &'a DB,
}

impl<'a> RequestLogRepo<'a> {
    pub fn new(conn: &'a DB) -> Self {
        Self { conn }
    }

    pub fn scope(
        &self,
        session_id: &str,
        session: bool,
        prefixes: Vec<String>,
    ) -> DbResult<Condition> {
        let backend = self.conn.get()?.get_database_backend();
        let mut scope = Condition::any();
        if session || prefixes.is_empty() {
            scope = scope.add(request_log::Column::SessionId.eq(session_id));
        }
        for prefix in prefixes {
            scope = scope.add(Self::prefix_path(backend, &prefix));
        }
        Ok(scope)
    }

    fn prefix_path(backend: DbBackend, prefix: &str) -> Condition {
        let path = Expr::col((request_log::Entity, request_log::Column::Path));
        Condition::any()
            .add(request_log::Column::Path.eq(format!("/{prefix}")))
            .add(match backend {
                // SQLite 默认的 LIKE 无法对 BINARY 索引做范围查询。
                DbBackend::Sqlite => path.binary(BinOper::Custom("GLOB"), format!("/{prefix}/*")),
                _ => path
                    .like(LikeExpr::new(format!("/{}/%", prefix.replace('_', "!_"))).escape('!')),
            })
    }

    pub async fn create_many(&self, models: Vec<Model>) -> DbResult<()> {
        super::insert_many(
            self.conn,
            models.into_iter().map(|model| request_log::ActiveModel {
                id: Set(uuid_or_new(model.id)),
                created_at: Set(timestamp_or_now(model.created_at)),
                session_id: Set(model.session_id),
                method: Set(model.method),
                protocol: Set(model.protocol.into()),
                status: Set(model.status),
                outcome: Set(model.outcome.map(Into::into)),
                duration: Set(model.duration),
                path: Set(model.path),
                ip: Set(model.ip),
                payload: Set(model.payload),
                ..Default::default()
            }),
        )
        .await
    }

    fn is_not_finish() -> Condition {
        Condition::all()
            .add(Outcome.is_null())
            .add(super::unexpired(
                request_log::Column::CreatedAt,
                get_config().log.expiration,
            ))
    }

    pub async fn update(&self, model: Model) -> DbResult<Model> {
        let mut update = request_log::Entity::update(request_log::ActiveModel {
            id: Set(model.id),
            outcome: non_default(model.outcome.map(Into::into)),
            duration: non_default(model.duration),
            payload: non_default(model.payload),
            ..Default::default()
        })
        .validate()?;
        if model.outcome.is_some() {
            update = update.filter(Self::is_not_finish());
        }
        Ok(update.exec(&self.conn.get()?).await?.into())
    }

    /// 每个 UUID 传入一条合并后的修改，未提供的字段保留原值。
    pub async fn update_many(&self, mut models: Vec<Model>) -> DbResult<()> {
        models.retain(|m| {
            m.status != 0 || m.outcome.is_some() || m.duration.is_some() || m.payload.is_some()
        });
        if models.is_empty() {
            return Ok(());
        }
        self.conn
            .with_tx(async move |tx| {
                for batch in models.chunks_mut(super::BATCH_SIZE) {
                    let rows = batch
                        .iter_mut()
                        .map(|m| {
                            (
                                m.id,
                                m.outcome.map(request_log::Outcome::from),
                                m.duration,
                                m.payload.take(),
                                (m.status != 0).then_some(m.status),
                                (m.status != 0)
                                    .then(|| request_log::Protocol::from(m.protocol.clone())),
                            )
                                .into()
                        })
                        .collect();

                    // SQLite 和 PostgreSQL 均按 VALUES 中的顺序命名列。
                    let [id, outcome, duration, payload, status, protocol] = [
                        "column1", "column2", "column3", "column4", "column5", "column6",
                    ]
                    .map(|name| Expr::col(("v", name)));
                    // SQLx 将 PostgreSQL 的 JSON 参数绑定为 jsonb，需与表列类型一致。
                    let payload = match tx.get_database_backend() {
                        DbBackend::Postgres => payload.cast_as("json"),
                        _ => payload,
                    };
                    let keep = |column, value| Func::coalesce([value, Expr::col(column)]);
                    tx.execute(
                        Query::update()
                            .table(request_log::Entity)
                            .from(TableRef::ValuesList(rows, "v".into_iden()))
                            .value(Outcome, keep(Outcome, outcome.clone()))
                            .value(Duration, keep(Duration, duration))
                            .value(Payload, keep(Payload, payload))
                            .value(Status, keep(Status, status))
                            .value(Protocol, keep(Protocol, protocol))
                            .and_where(Expr::col(Id).eq(id))
                            .cond_where(
                                Condition::any()
                                    .add(outcome.is_null())
                                    .add(Self::is_not_finish()),
                            ),
                    )
                    .await?;
                }
                Ok(())
            })
            .await
    }

    pub async fn delete_many(&self, where_condition: Condition) -> DbResult<u64> {
        Ok(request_log::Entity::delete_many()
            .filter(where_condition)
            .exec(&self.conn.get()?)
            .await?
            .rows_affected)
    }

    pub async fn get_by_id(&self, id: Uuid) -> DbResult<Option<Model>> {
        Ok(request_log::Entity::find_by_id(id)
            .filter(super::unexpired(
                request_log::Column::CreatedAt,
                get_config().log.expiration,
            ))
            .find_with_related(request_interaction::Entity)
            .order_by_asc(request_interaction::Column::CreatedAt)
            .all(&self.conn.get()?)
            .await?
            .into_iter()
            .next()
            .map(|(request_log, interactions)| {
                let mut model: Model = request_log.into();
                model.interactions = interactions.into_iter().map(Into::into).collect();
                model
            }))
    }

    pub async fn list(
        &self,
        where_condition: Condition,
        sort: request_log::Column,
        order: Order,
        offset: u64,
        limit: u64,
    ) -> DbResult<(Vec<Model>, u64)> {
        let db = self.conn.get()?;
        let query = request_log::Entity::find()
            .filter(where_condition)
            .filter(super::unexpired(
                request_log::Column::CreatedAt,
                get_config().log.expiration,
            ));
        let total = query.clone().select_only().column(Id).count(&db).await?;
        let logs = query
            .select_except([Payload])
            .order_by(sort, order)
            .order_by_desc(Id)
            .offset(offset)
            .limit(limit)
            .all(&db)
            .await?;
        Ok((logs.into_iter().map(Into::into).collect(), total))
    }
}
