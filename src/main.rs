mod category;
mod config;
mod db;
mod error;
mod health;
mod logging;
mod shutdown;
mod state;

use anyhow::{Context, Result};
use axum::{Router, extract::State, routing::get};
use config::Config;
use state::AppState;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

#[tokio::main]
async fn main() -> Result<()> {
    // Read and validate configuration
    let config = Config::load()?;
    logging::init();

    // Connect to the database (fail fast)
    let db = db::connect(&config).await?;
    tracing::info!(database = %config.db_name, "connected to database");
    let state = AppState { db: db.clone() };

    // Router
    let app = Router::new()
        .route("/", get(hello))
        .route("/health", get(health::health_check))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(state);

    // Open port
    let addr = config.app_addr();
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to open port {addr}"))?;
    tracing::info!("server running at http://{addr}");

    // Run the server
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown::signal())
        .await?;

    db.close().await;
    tracing::info!("server shutdown properly");

    Ok(())
}

async fn hello(State(state): State<AppState>) -> String {
    format!("Hello from Rust! Connections in pool: {}", state.db.size())
}
