//! The error type every handler returns, and how it becomes an HTTP response.

use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use tracing::Span;

/// An error that ends a request.
///
/// It is sent as `{"error": "..."}` with the status code listed on each
/// variant. The message is also recorded in the `error` field of the
/// request's log span.
#[derive(Debug)]
pub enum AppError {
    /// 404: the resource or route does not exist.
    NotFound(String),
    /// 400: the input breaks a rule, e.g. an empty name.
    Validation(String),
    /// 409: the request clashes with existing data, e.g. a duplicate name.
    Conflict(String),
    /// 500: the database failed unexpectedly.
    ///
    /// The real error is only logged. The client gets a generic message, so
    /// internal details do not leak.
    Database(sqlx::Error),
    /// Any status with a message, e.g. when axum rejects a body that is not
    /// valid JSON.
    Rejection(StatusCode, String),
}

/// The JSON body sent for every error.
#[derive(Serialize)]
struct ErrorResponse {
    /// What went wrong, written for the client to read.
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            AppError::Database(err) => {
                tracing::error!(error = %err, "database error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_string(),
                )
            }
            AppError::Rejection(status, msg) => (status, msg),
        };
        Span::current().record("error", message.as_str());
        (status, Json(ErrorResponse { error: message })).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

/// Puts every field error on one line, separated by `; `.
impl From<validator::ValidationErrors> for AppError {
    fn from(errors: validator::ValidationErrors) -> Self {
        AppError::Validation(errors.to_string().replace('\n', "; "))
    }
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::Rejection(rejection.status(), rejection.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(rejection: PathRejection) -> Self {
        AppError::Rejection(rejection.status(), rejection.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(rejection: QueryRejection) -> Self {
        AppError::Rejection(rejection.status(), rejection.body_text())
    }
}
