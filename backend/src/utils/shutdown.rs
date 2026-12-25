use std::sync::LazyLock;
use tokio::signal;
use tokio_util::{sync::CancellationToken, task::TaskTracker};

pub fn get_shutdown() -> &'static Shutdown {
    static SHUTDOWN: LazyLock<Shutdown> = LazyLock::new(Shutdown::default);
    &SHUTDOWN
}

#[derive(Clone, Default)]
pub struct Shutdown {
    pub token: CancellationToken,
    pub tasks: TaskTracker,
}

impl Shutdown {
    pub async fn close_and_wait(&self) {
        self.tasks.close();
        self.tasks.wait().await;
    }
}

pub async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            println!("\nReceived Ctrl+C, shutting down gracefully...");
        }
        _ = terminate => {
            println!("\nReceived SIGTERM, shutting down gracefully...");
        }
    }
    get_shutdown().token.cancel();
}
