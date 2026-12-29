use crate::{
    domain::{request_interaction::Model as RequestInteraction, request_log::Model as RequestLog},
    infra::{DB, DbResult, get_db},
    repo::{RequestInteractionRepo, RequestLogRepo},
};
use LogEvent::{Create, Interaction, Update};
use std::{collections::HashMap, sync::OnceLock, time::Duration};
use tokio::{
    sync::mpsc,
    time::{self, MissedTickBehavior},
};
use uuid::Uuid;

const CAPACITY: usize = 10_000;
const FLUSH_SIZE: usize = 1_000;

pub type LogQueueSender = mpsc::Sender<LogEvent>;

// 全局只保留弱引用，停机时最后一个请求释放发送端后，消费者即可排空退出。
static LOG_QUEUE: OnceLock<mpsc::WeakSender<LogEvent>> = OnceLock::new();

pub fn init_log_queue() -> impl AsyncFnOnce() {
    let (queue, worker) = LogWorker::init_channel();
    LOG_QUEUE
        .set(queue.downgrade())
        .expect("log queue already initialized");
    let task = tokio::spawn(worker.run(get_db()));
    async move || {
        drop(queue);
        task.await.expect("log worker failed");
    }
}

pub fn get_log_queue() -> Option<LogQueueSender> {
    LOG_QUEUE.get().and_then(mpsc::WeakSender::upgrade)
}

pub enum LogEvent {
    Create(RequestLog),
    Update(RequestLog),
    Interaction(RequestInteraction),
}

pub struct LogWorker {
    receiver: mpsc::Receiver<LogEvent>,
    logs: HashMap<Uuid, LogEvent>,
}

impl LogWorker {
    pub fn init_channel() -> (LogQueueSender, Self) {
        let (sender, receiver) = mpsc::channel(CAPACITY);
        (
            sender,
            Self {
                receiver,
                logs: HashMap::new(),
            },
        )
    }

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
            Create(log) | Update(log) => log.id,
            Interaction(row) => row.id,
        };
        match (self.logs.get_mut(&id), event) {
            (Some(Create(log) | Update(log)), Update(patch)) => {
                // 状态码和协议一起更新，纯结束事件的默认值不能覆盖它们。
                if patch.status != 0 {
                    log.status = patch.status;
                    log.protocol = patch.protocol;
                }
                if patch.payload.is_some() {
                    log.payload = patch.payload;
                }
                if log.outcome.is_none() && patch.outcome.is_some() {
                    log.outcome = patch.outcome;
                    log.duration = patch.duration;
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
                Update(log) => updates.push(log),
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
