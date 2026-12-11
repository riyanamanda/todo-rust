mod category;
mod config;
mod db;
mod error;
mod extract;
mod health;
mod logging;
mod shutdown;
mod state;

use anyhow::{Context, Result};
use axum::{Router, http::StatusCode, routing::get};
use category::{repository::CategoryRepository, service::CategoryService};
use config::Config;
use error::AppError;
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

    let category_repo = CategoryRepository::new(db.clone());
    let category_service = CategoryService::new(category_repo);

    let state = AppState {
        db: db.clone(),
        categories: category_service,
    };

    // Router
    let api = Router::new().merge(category::handler::routes());
    let app = Router::new()
        .route("/health", get(health::health_check))
        .nest("/api", api)
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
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

async fn route_not_found() -> AppError {
    AppError::NotFound("route not found".to_string())
}

async fn method_not_allowed() -> AppError {
    AppError::Rejection(
        StatusCode::METHOD_NOT_ALLOWED,
        "method not allowed".to_string(),
    )
}
