mod config;
mod db;

use anyhow::{Context, Result};
use axum::{Router, routing::get};
use config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    // Read and validate configuration
    let config = Config::load()?;

    // Connect to the database (fail fast)
    let db = db::connect(&config).await?;
    println!("Connected to database `{}`", config.db_name);

    // Router
    let app = Router::new().route("/", get(hello));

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

async fn hello() -> &'static str {
    "Halo dari Rust!"
}
