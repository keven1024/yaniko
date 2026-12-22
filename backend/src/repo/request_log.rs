use crate::infra::{DB, DbResult};

use sea_orm::entity::prelude::Uuid;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DbBackend, EntityTrait, ExprTrait, NotSet, Order,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
    sea_query::{BinOper, Expr, LikeExpr},
};

use crate::{
    config::get_config,
    domain::request_log::Model,
    schema::{request_interaction, request_log},
    utils::non_default,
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

    pub async fn create(&self, model: Model) -> DbResult<Model> {
        Ok(request_log::ActiveModel {
            id: if model.id.is_nil() {
                NotSet
            } else {
                Set(model.id)
            },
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
        }
        .insert(&self.conn.get()?)
        .await?
        .into())
    }

    pub async fn update(&self, model: Model) -> DbResult<Model> {
        use request_log::Column;

        let mut update = request_log::Entity::update(request_log::ActiveModel {
            id: Set(model.id),
            outcome: non_default(model.outcome.map(Into::into)),
            duration: non_default(model.duration),
            payload: non_default(model.payload),
            ..Default::default()
        })
        .validate()?;
        if model.outcome.is_some() {
            update = update
                .filter(Column::Outcome.is_null())
                .filter(super::unexpired(
                    Column::CreatedAt,
                    get_config().log.expiration,
                ));
        }
        Ok(update.exec(&self.conn.get()?).await?.into())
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
        let total = query
            .clone()
            .select_only()
            .column(request_log::Column::Id)
            .count(&db)
            .await?;
        let logs = query
            .select_except([request_log::Column::Payload])
            .order_by(sort, order)
            .order_by_desc(request_log::Column::Id)
            .offset(offset)
            .limit(limit)
            .all(&db)
            .await?;
        Ok((logs.into_iter().map(Into::into).collect(), total))
    }
}
