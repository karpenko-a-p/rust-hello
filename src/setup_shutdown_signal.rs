use tokio::signal;
use tracing::info;

pub async fn setup_shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("Cant setup handler Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Cant setup handler SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Termination signal has been received. Graceful shutdown is in progress...");
}
