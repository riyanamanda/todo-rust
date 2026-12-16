//! Builds the HTTP router: routes, shared state and middleware.

use std::time::Duration;

use axum::{
    Router,
    extract::{MatchedPath, Request},
    http::StatusCode,
    middleware::{self, Next},
    response::Response,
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

/// Builds the complete router for the app.
///
/// Creates the repositories and services on top of `db`, mounts the domain
/// routes under `/api` next to `/health`, and adds middleware that gives
/// every request an `x-request-id` header and logs it.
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
                .layer(PropagateRequestIdLayer::x_request_id())
                .layer(middleware::from_fn(request_timeout)),
        )
        .with_state(state)
}

/// Longest time one request may take before it is answered with 503.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Stops a request that takes longer than [`REQUEST_TIMEOUT`].
///
/// The handler is dropped, so it stops at the `.await` it is waiting on.
async fn request_timeout(request: Request, next: Next) -> Result<Response, AppError> {
    tokio::time::timeout(REQUEST_TIMEOUT, next.run(request))
        .await
        .map_err(|_| AppError::Timeout)
}

/// Creates the tracing span that wraps one request.
///
/// Every log line written while handling the request carries these fields.
/// `error` starts empty; [`AppError`] fills it in when the request fails.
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

/// Answers a path that matches no route with 404.
async fn route_not_found() -> AppError {
    AppError::NotFound("route not found".to_string())
}

/// Answers a known path called with the wrong HTTP method with 405.
async fn method_not_allowed() -> AppError {
    AppError::Rejection(
        StatusCode::METHOD_NOT_ALLOWED,
        "method not allowed".to_string(),
    )
}
