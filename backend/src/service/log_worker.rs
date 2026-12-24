use crate::{
    domain::{
        request_interaction::Model as RequestInteraction,
        request_log::{Model as RequestLog, Outcome},
    },
    infra::{DB, DbResult, get_db},
    repo::{RequestInteractionRepo, RequestLogRepo},
};
use LogEvent::{Create, Interaction, Update};
use serde_json::Value;
use std::{collections::HashMap, sync::OnceLock, time::Duration};
use tokio::{
    sync::{mpsc, watch},
    time::{self, MissedTickBehavior},
};
use uuid::Uuid;

const CAPACITY: usize = 10_000;
const FLUSH_SIZE: usize = 1_000;

static LOG_WORKER: OnceLock<LogWorker> = OnceLock::new();

pub fn init_log_worker() -> impl AsyncFnOnce() {
    let (worker, writer, stop) = LogWorker::channel();
    assert!(
        LOG_WORKER.set(worker).is_ok(),
        "log worker already initialized"
    );
    let task = tokio::spawn(writer.run(get_db()));
    async move || {
        stop();
        task.await.expect("log worker failed");
    }
}

pub fn get_log_worker() -> Option<LogWorker> {
    LOG_WORKER.get().cloned()
}

pub enum LogEvent {
    Create(RequestLog),
    Update {
        id: Uuid,
        payload: Option<Value>,
        finish: Option<(Outcome, f64)>,
    },
    Interaction(RequestInteraction),
}

#[derive(Clone)]
pub struct LogWorker {
    sender: watch::Receiver<Option<mpsc::Sender<LogEvent>>>,
}

impl LogWorker {
    pub(crate) fn channel() -> (Self, LogWriter, impl FnOnce()) {
        let (sender, receiver) = mpsc::channel(CAPACITY);
        // 停机时停止发放新发送端，已有请求和取消任务仍能写完终态。
        let (stop, sender) = watch::channel(Some(sender));
        (
            Self { sender },
            LogWriter {
                receiver,
                logs: HashMap::new(),
            },
            move || {
                stop.send_replace(None);
            },
        )
    }

    pub(super) fn sender(&self) -> Option<mpsc::Sender<LogEvent>> {
        self.sender.borrow().clone()
    }

    pub(super) async fn closed(&self) {
        let _ = self.sender.clone().wait_for(Option::is_none).await;
    }
}

pub struct LogWriter {
    receiver: mpsc::Receiver<LogEvent>,
    logs: HashMap<Uuid, LogEvent>,
}

impl LogWriter {
    pub async fn run(mut self, db: &DB) {
        let mut timer = time::interval(Duration::from_secs(1));
        timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
        timer.tick().await;
        loop {
            tokio::select! {
                event = self.receiver.recv() => {
                    let Some(event) = event else { break };
                    self.merge(event);
                    if self.logs.len() < FLUSH_SIZE { continue; }
                }
                _ = timer.tick() => {}
            }
            self.flush(db).await;
        }
        self.flush(db).await;
    }

    fn merge(&mut self, event: LogEvent) {
        let id = match &event {
            Create(log) => log.id,
            Update { id, .. } => *id,
            Interaction(row) => row.id,
        };
        match (self.logs.get_mut(&id), event) {
            (
                Some(Create(log)),
                Update {
                    payload, finish, ..
                },
            ) => {
                if payload.is_some() {
                    log.payload = payload;
                }
                if log.outcome.is_none()
                    && let Some((outcome, duration)) = finish
                {
                    log.outcome = Some(outcome);
                    log.duration = Some(duration);
                }
            }
            (
                Some(Update {
                    payload: previous,
                    finish: first,
                    ..
                }),
                Update {
                    payload, finish, ..
                },
            ) => {
                if payload.is_some() {
                    *previous = payload;
                }
                if first.is_none() {
                    *first = finish;
                }
            }
            (_, event) => {
                self.logs.insert(id, event);
            }
        }
    }

    async fn flush(&mut self, db: &DB) {
        if self.logs.is_empty() {
            return;
        }
        let mut creates = Vec::new();
        let mut updates = Vec::new();
        let mut interactions = Vec::new();
        for (_, event) in self.logs.drain() {
            match event {
                Create(log) => creates.push(log),
                Update {
                    id,
                    payload,
                    finish,
                } => {
                    let (outcome, duration) = finish.unzip();
                    updates.push(RequestLog {
                        id,
                        payload,
                        outcome,
                        duration,
                        ..Default::default()
                    });
                }
                Interaction(row) => interactions.push(row),
            }
        }
        let logs = RequestLogRepo::new(db);
        let interaction_repo = RequestInteractionRepo::new(db);
        save(creates, |rows| logs.create_many(rows)).await;
        save(updates, |rows| logs.update_many(rows)).await;
        save(interactions, |rows| interaction_repo.create_many(rows)).await;
    }
}

async fn save<T>(rows: Vec<T>, write: impl AsyncFnOnce(Vec<T>) -> DbResult<()>) {
    let count = rows.len();
    if count > 0
        && let Err(error) = write(rows).await
    {
        tracing::error!(%error, count, "failed to save request log batch");
    }
}
