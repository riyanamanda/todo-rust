pub async fn signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to listen for Ctrl+C");

    tracing::info!("shutdown signal received, finishing in-flight requests...")
}
