//! The error type every handler returns, and how it becomes an HTTP response.

use std::collections::BTreeMap;

use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::Value;
use tracing::Span;

/// An error that ends a request.
///
/// It is sent as `{"error": {"code": "...", "message": "..."}}` with the
/// status code listed on each variant. The message is also recorded in the
/// `error` field of the request's log span.
#[derive(Debug)]
pub enum AppError {
    /// 404: the resource or route does not exist.
    NotFound(String),
    /// 400: the input breaks a rule, e.g. an empty name.
    ///
    /// Sent with `details`, the rule each field broke.
    Validation {
        /// Explanation for developers, e.g. `validation failed`.
        message: String,
        /// The rule each field broke.
        details: FieldErrors,
    },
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
    /// 503: the request took longer than the server allows.
    Timeout,
}

impl AppError {
    /// A validation error for one field, from a rule that has no settings,
    /// e.g. an id that does not exist.
    pub fn invalid_field(field: &str, code: &str, message: String) -> Self {
        let error = FieldError {
            code: code.to_string(),
            params: BTreeMap::new(),
        };
        AppError::Validation {
            message,
            details: BTreeMap::from([(field.to_string(), error)]),
        }
    }
}

/// The JSON body sent for every error.
#[derive(Serialize)]
struct ErrorResponse {
    /// What went wrong, written for the client to read.
    error: ErrorBody,
}

/// What went wrong.
#[derive(Serialize)]
struct ErrorBody {
    /// Stable, machine-readable kind of error, e.g. `NOT_FOUND`.
    ///
    /// Clients branch on it and translate it for their users.
    code: &'static str,
    /// Explanation for developers, always in English.
    ///
    /// It may change at any time, so clients must not depend on it or show
    /// it to their users.
    message: String,
    /// The rule each field broke. Only sent with `VALIDATION_ERROR`.
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<FieldErrors>,
}

/// The rule each field broke, keyed by field name.
///
/// A `BTreeMap` keeps the fields sorted, so the JSON comes out the same
/// every time.
pub type FieldErrors = BTreeMap<String, FieldError>;

/// A rule that one field broke, sent under `details`.
#[derive(Debug, Serialize)]
pub struct FieldError {
    /// Which rule failed, e.g. `required` or `length`.
    pub code: String,
    /// The rule's settings, e.g. `{"min": 1, "max": 50}` for `length`.
    ///
    /// Never holds the value the client sent, which may be a secret such
    /// as a password.
    pub params: BTreeMap<String, Value>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message, details) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "NOT_FOUND", msg, None),
            AppError::Validation { message, details } => (
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                message,
                Some(details),
            ),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "CONFLICT", msg, None),
            AppError::Database(err) => {
                tracing::error!(error = %err, "database error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    "internal server error".to_string(),
                    None,
                )
            }
            AppError::Rejection(status, msg) => (status, rejection_code(status), msg, None),
            AppError::Timeout => (
                StatusCode::SERVICE_UNAVAILABLE,
                "TIMEOUT",
                "request took too long".to_string(),
                None,
            ),
        };
        Span::current().record("error", message.as_str());
        let body = ErrorResponse {
            error: ErrorBody {
                code,
                message,
                details,
            },
        };
        (status, Json(body)).into_response()
    }
}

/// Picks the `code` for a request that axum rejected, from its status.
fn rejection_code(status: StatusCode) -> &'static str {
    match status {
        StatusCode::METHOD_NOT_ALLOWED => "METHOD_NOT_ALLOWED",
        StatusCode::PAYLOAD_TOO_LARGE => "PAYLOAD_TOO_LARGE",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "UNSUPPORTED_MEDIA_TYPE",
        StatusCode::UNPROCESSABLE_ENTITY => "INVALID_BODY",
        _ => "BAD_REQUEST",
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

/// Keeps the first rule each field broke.
impl From<validator::ValidationErrors> for AppError {
    fn from(errors: validator::ValidationErrors) -> Self {
        let details = errors
            .field_errors()
            .into_iter()
            .filter_map(|(field, errs)| {
                let first = errs.first()?;
                Some((field.to_string(), FieldError::from(first)))
            })
            .collect();

        AppError::Validation {
            message: "validation failed".to_string(),
            details,
        }
    }
}

/// Copies the rule's code and settings, leaving out the value the client sent.
impl From<&validator::ValidationError> for FieldError {
    fn from(err: &validator::ValidationError) -> Self {
        let params = err
            .params
            .iter()
            .filter(|(name, _)| *name != "value")
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect();

        FieldError {
            code: err.code.to_string(),
            params,
        }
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
