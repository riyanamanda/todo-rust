use axum::{Router, http::StatusCode, routing::get};
use sqlx::PgPool;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::{
    domain::{
        category::{self, repository::PgCategoryRepository, service::CategoryService},
        todo::{self, repository::PgTodoRepository, service::TodoService},
    },
    error::AppError,
    health,
    state::AppState,
};

pub fn build(db: PgPool) -> Router {
    let category_repo = PgCategoryRepository::new(db.clone());
    let category_service = CategoryService::new(category_repo);
    let todo_repo = PgTodoRepository::new(db.clone());
    let todo_service = TodoService::new(todo_repo);

    let state = AppState {
        db,
        categories: category_service,
        todos: todo_service,
    };

    let api = Router::new()
        .merge(category::handler::routes())
        .merge(todo::handler::routes());

    Router::new()
        .route("/health", get(health::health_check))
        .nest("/api", api)
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(state)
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
