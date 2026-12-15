//! Waiting for the signal to stop the server.

/// Waits until the process is asked to stop.
///
/// That is Ctrl+C, or on Unix also `SIGTERM`, which `docker stop` sends.
/// Pass it to axum's `with_graceful_shutdown` so requests already running
/// can finish before the server exits.
///
/// # Panics
///
/// Panics if the app cannot listen for these signals.
pub async fn signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {}
    }

    tracing::info!("shutdown signal received, finishing in-flight requests");
}
