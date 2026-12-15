//! Extractors that report bad input as an [`AppError`].
//!
//! axum's own `Json`, `Path` and `Query` answer bad input with plain text.
//! These wrappers do the same work but turn the rejection into an
//! [`AppError`], so every error the API sends has the same JSON shape.

use axum::{
    extract::{FromRequest, FromRequestParts},
    response::{IntoResponse, Response},
};

use crate::error::AppError;

/// Like `axum::Json`, but a bad body becomes an [`AppError`].
///
/// It also works as a response: `AppJson(value)` sends `value` as JSON.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct AppJson<T>(pub T);

impl<T> IntoResponse for AppJson<T>
where
    axum::Json<T>: IntoResponse,
{
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}

/// Like `axum::extract::Path`, but a bad path parameter becomes an [`AppError`].
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(AppError))]
pub struct AppPath<T>(pub T);

/// Like `axum::extract::Query`, but a bad query string becomes an [`AppError`].
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(AppError))]
pub struct AppQuery<T>(pub T);
