//! Starts the todo-app server.
//!
//! Loads the config, connects to Postgres, runs migrations, then serves HTTP
//! until Ctrl+C or `SIGTERM`, letting requests in flight finish first.

use anyhow::{Context, Result};
use todo_app::{app, config::Config, db, logging, shutdown};

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::load()?;
    logging::init();

    let db = db::connect(&config).await?;
    tracing::info!(database = %config.db_name, "connected to database");

    db::migrate(&db).await?;
    tracing::info!("database migrations are up to date");

    let router = app::build(db.clone());

    let addr = config.app_addr();
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to open port {addr}"))?;
    tracing::info!(%addr, version = env!("CARGO_PKG_VERSION"), "server running");

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown::signal())
        .await?;

    db.close().await;
    tracing::info!("server shut down properly");

    Ok(())
}
