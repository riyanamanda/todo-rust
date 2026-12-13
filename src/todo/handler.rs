use axum::{Router, extract::State, http::StatusCode, routing::get};

use crate::{error::AppError, extract::AppJson, state::AppState};

use super::model::{TodoInput, TodoResponse};

pub fn routes() -> Router<AppState> {
    let v1 = Router::new().route("/todos", get(list).post(create));

    Router::new().nest("/v1", v1)
}

async fn list(State(state): State<AppState>) -> Result<AppJson<Vec<TodoResponse>>, AppError> {
    let todos = state.todos.list().await?;
    Ok(AppJson(todos))
}

async fn create(
    State(state): State<AppState>,
    AppJson(input): AppJson<TodoInput>,
) -> Result<(StatusCode, AppJson<TodoResponse>), AppError> {
    let todo = state.todos.create(input).await?;
    Ok((StatusCode::CREATED, AppJson(todo)))
}
