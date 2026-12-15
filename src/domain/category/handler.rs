//! HTTP routes for categories.

use axum::{Router, extract::State, http::StatusCode, routing::get};

use crate::{
    error::AppError,
    http::{
        extract::{AppJson, AppPath},
        response::Data,
    },
    state::AppState,
};

use super::model::{Category, CategoryInput};

/// Routes under `/v1/categories`; [`app::build`](crate::app::build) mounts them under `/api`.
pub fn routes() -> Router<AppState> {
    let v1 = Router::new()
        .route("/categories", get(list).post(create))
        .route(
            "/categories/{id}",
            get(get_by_id).patch(update).delete(delete),
        );

    Router::new().nest("/v1", v1)
}

/// `GET /api/v1/categories`: lists every category.
async fn list(State(state): State<AppState>) -> Result<AppJson<Data<Vec<Category>>>, AppError> {
    let categories = state.categories.list().await?;
    Ok(AppJson(Data { data: categories }))
}

/// `GET /api/v1/categories/{id}`: returns one category.
async fn get_by_id(
    State(state): State<AppState>,
    AppPath(id): AppPath<i64>,
) -> Result<AppJson<Data<Category>>, AppError> {
    let category = state.categories.get(id).await?;
    Ok(AppJson(Data { data: category }))
}

/// `POST /api/v1/categories`: creates a category and answers 201.
async fn create(
    State(state): State<AppState>,
    AppJson(input): AppJson<CategoryInput>,
) -> Result<(StatusCode, AppJson<Data<Category>>), AppError> {
    let category = state.categories.create(input).await?;
    Ok((StatusCode::CREATED, AppJson(Data { data: category })))
}

/// `PATCH /api/v1/categories/{id}`: renames a category.
async fn update(
    State(state): State<AppState>,
    AppPath(id): AppPath<i64>,
    AppJson(input): AppJson<CategoryInput>,
) -> Result<AppJson<Data<Category>>, AppError> {
    let category = state.categories.update(id, input).await?;
    Ok(AppJson(Data { data: category }))
}

/// `DELETE /api/v1/categories/{id}`: deletes a category and answers 204.
async fn delete(
    State(state): State<AppState>,
    AppPath(id): AppPath<i64>,
) -> Result<StatusCode, AppError> {
    state.categories.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
