//! HTTP routes for todos.

use axum::{Router, extract::State, http::StatusCode, routing::get};

use crate::{
    error::AppError,
    http::{
        extract::{AppJson, AppPath, AppQuery},
        response::Data,
    },
    pagination::{Page, Pagination},
    state::AppState,
};

use super::model::{TodoFilter, TodoInput, TodoPatch, TodoResponse};

/// Routes under `/v1/todos`; [`app::build`](crate::app::build) mounts them under `/api`.
pub fn routes() -> Router<AppState> {
    let v1 = Router::new()
        .route("/todos", get(list).post(create))
        .route("/todos/{id}", get(get_by_id).patch(update).delete(delete));

    Router::new().nest("/v1", v1)
}

/// `GET /api/v1/todos`: lists todos one page at a time.
///
/// The query string can hold both [`TodoFilter`] and [`Pagination`]
/// parameters, e.g. `?completed=false&page=2`.
async fn list(
    State(state): State<AppState>,
    AppQuery(filter): AppQuery<TodoFilter>,
    AppQuery(pagination): AppQuery<Pagination>,
) -> Result<AppJson<Page<TodoResponse>>, AppError> {
    let todos = state.todos.list(filter, pagination).await?;
    Ok(AppJson(todos))
}

/// `POST /api/v1/todos`: creates a todo and answers 201.
async fn create(
    State(state): State<AppState>,
    AppJson(input): AppJson<TodoInput>,
) -> Result<(StatusCode, AppJson<Data<TodoResponse>>), AppError> {
    let todo = state.todos.create(input).await?;
    Ok((StatusCode::CREATED, AppJson(Data { data: todo })))
}

/// `GET /api/v1/todos/{id}`: returns one todo.
async fn get_by_id(
    State(state): State<AppState>,
    AppPath(id): AppPath<i64>,
) -> Result<AppJson<Data<TodoResponse>>, AppError> {
    let todo = state.todos.get(id).await?;
    Ok(AppJson(Data { data: todo }))
}

/// `PATCH /api/v1/todos/{id}`: changes only the fields present in the body.
async fn update(
    State(state): State<AppState>,
    AppPath(id): AppPath<i64>,
    AppJson(input): AppJson<TodoPatch>,
) -> Result<AppJson<Data<TodoResponse>>, AppError> {
    let todo = state.todos.update(id, input).await?;
    Ok(AppJson(Data { data: todo }))
}

/// `DELETE /api/v1/todos/{id}`: deletes a todo and answers 204.
async fn delete(
    State(state): State<AppState>,
    AppPath(id): AppPath<i64>,
) -> Result<StatusCode, AppError> {
    state.todos.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
