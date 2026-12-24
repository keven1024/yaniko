use crate::{
    domain::{
        request_interaction::Model as Interaction,
        request_log::{Model as RequestLog, Outcome},
    },
    infra::{DB, DbResult, get_db},
    repo::{RequestInteractionRepo, RequestLogRepo},
};
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::{mpsc, oneshot},
    time::{self, MissedTickBehavior},
};
use uuid::Uuid;

const CAPACITY: usize = 10_000;
const FLUSH_EVENTS: usize = 1_000;

static LOG_WORKER: OnceLock<LogWorker> = OnceLock::new();

pub fn init_log_worker() -> impl AsyncFnOnce() {
    let (worker, writer, stop) = LogWorker::channel();
    assert!(
        LOG_WORKER.set(worker).is_ok(),
        "log worker already initialized"
    );
    let task = tokio::spawn(writer.run(get_db()));
    async move || {
        let _ = stop.send(());
        task.await.expect("log worker failed");
    }
}

pub fn get_log_worker() -> Option<LogWorker> {
    LOG_WORKER.get().cloned()
}
#[derive(Clone)]
pub struct LogWorker {
    pub(super) sender: mpsc::Sender<LogEvent>,
    dropped: Arc<AtomicUsize>,
}

impl LogWorker {
    pub(crate) fn channel() -> (Self, LogWriter, oneshot::Sender<()>) {
        let (sender, receiver) = mpsc::channel(CAPACITY);
        let (stop, shutdown) = oneshot::channel();
        let worker = Self {
            sender,
            dropped: Arc::default(),
        };
        let writer = LogWriter {
            receiver,
            dropped: worker.dropped.clone(),
            shutdown,
        };
        (worker, writer, stop)
    }
}
