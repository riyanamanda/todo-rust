use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};

use crate::{error::AppError, state::AppState};

use super::model::{Category, CategoryInput};

pub fn routes() -> Router<AppState> {
    let v1 = Router::new()
        .route("/categories", get(list).post(create))
        .route(
            "/categories/{id}",
            get(get_by_id).patch(update).delete(delete),
        );

    Router::new().nest("/v1", v1)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<Category>>, AppError> {
    let categories = state.categories.list().await?;
    Ok(Json(categories))
}

async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Category>, AppError> {
    let category = state.categories.get(id).await?;
    Ok(Json(category))
}

async fn create(
    State(state): State<AppState>,
    Json(input): Json<CategoryInput>,
) -> Result<(StatusCode, Json<Category>), AppError> {
    let category = state.categories.create(input).await?;
    Ok((StatusCode::CREATED, Json(category)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<CategoryInput>,
) -> Result<Json<Category>, AppError> {
    let category = state.categories.update(id, input).await?;
    Ok(Json(category))
}

async fn delete(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    state.categories.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
