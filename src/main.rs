mod config;
mod db;
mod health;
mod state;

use anyhow::{Context, Result};
use axum::{Router, extract::State, routing::get};
use config::Config;
use state::AppState;

#[tokio::main]
async fn main() -> Result<()> {
    // Read and validate configuration
    let config = Config::load()?;

    // Connect to the database (fail fast)
    let db = db::connect(&config).await?;
    println!("Connected to database `{}`", config.db_name);
    let state = AppState { db };

    // Router
    let app = Router::new()
        .route("/", get(hello))
        .route("/health", get(health::health_check))
        .with_state(state);

    // Open port
    let addr = config.app_addr();
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to open port {addr}"))?;

    println!("Server running at http://{addr}");

    // Run the server
    axum::serve(listener, app).await?;
    Ok(())
}

async fn hello(State(state): State<AppState>) -> String {
    format!("Hello from Rust! Connections in pool: {}", state.db.size())
}
