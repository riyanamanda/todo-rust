//! The `/health` endpoint, for load balancers and uptime checks.

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;

use crate::state::AppState;

/// Body returned by [`health_check`].
#[derive(Serialize)]
pub struct HealthResponse {
    /// `"ok"` when the database answers, otherwise `"error"`.
    status: &'static str,
    /// `"ok"` or `"unreachable"`.
    database: &'static str,
}

/// `GET /health`: checks that the server is up and the database answers.
///
/// Answers 200 when `SELECT 1` succeeds, otherwise 503, so a load balancer
/// or Docker health check knows to stop sending traffic here.
pub async fn health_check(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => (
            StatusCode::OK,
            Json(HealthResponse {
                status: "ok",
                database: "ok",
            }),
        ),
        Err(err) => {
            tracing::error!(error = %err, "health check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(HealthResponse {
                    status: "error",
                    database: "unreachable",
                }),
            )
        }
    }
}
