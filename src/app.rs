use axum::{
    Router,
    extract::{MatchedPath, Request},
    http::StatusCode,
    routing::get,
};
use sqlx::PgPool;
use tower::ServiceBuilder;
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::{Level, Span, field::Empty};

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
            ServiceBuilder::new()
                .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(make_span)
                        .on_response(DefaultOnResponse::new().level(Level::INFO)),
                )
                .layer(PropagateRequestIdLayer::x_request_id()),
        )
        .with_state(state)
}

// fields shared by every log line written while handling this request
fn make_span(request: &Request) -> Span {
    let request_id = request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str);

    tracing::info_span!(
        "request",
        method = %request.method(),
        route,
        uri = %request.uri(),
        request_id,
        error = Empty
    )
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
