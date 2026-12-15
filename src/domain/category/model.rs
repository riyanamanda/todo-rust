//! Data types for categories.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// A category as stored in the database and returned by the API.
#[derive(Debug, Clone, Serialize)]
pub struct Category {
    pub id: i64,
    /// Unique across all categories.
    pub name: String,
    pub created_at: DateTime<Utc>,
    /// Same as `created_at` until the category is renamed.
    pub updated_at: DateTime<Utc>,
}

/// Request body for creating or renaming a category.
#[derive(Debug, Deserialize, Validate)]
pub struct CategoryInput {
    /// 1–50 characters after spaces around it are trimmed.
    #[validate(length(min = 1, max = 50, message = "must be 1-50 characters"))]
    pub name: String,
}
