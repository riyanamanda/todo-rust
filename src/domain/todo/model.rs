//! Data types for todos: database rows, request and response bodies, filters.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// One todo row from the database, joined with its category's name.
///
/// Turned into a [`TodoResponse`] before it is sent to the client.
#[derive(Debug, Clone)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    pub category_id: i64,
    pub category_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A todo as the API returns it, with its category nested inside.
#[derive(Debug, Serialize)]
pub struct TodoResponse {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    /// The category this todo belongs to.
    pub category: TodoCategory,
    pub created_at: DateTime<Utc>,
    /// Same as `created_at` until the todo is first updated.
    pub updated_at: DateTime<Utc>,
}

/// The short category info nested inside a [`TodoResponse`].
#[derive(Debug, Serialize)]
pub struct TodoCategory {
    pub id: i64,
    pub name: String,
}

/// Request body for creating a todo.
///
/// Both fields are `Option` so that a missing or misspelled field still
/// reaches validation and is reported as `required`, instead of failing
/// while the JSON is read.
#[derive(Debug, Deserialize, Validate)]
pub struct TodoInput {
    /// Required; 1–200 characters after spaces around it are trimmed.
    #[validate(required, length(min = 1, max = 200))]
    pub title: Option<String>,
    /// Required; must be the id of an existing category.
    #[validate(required)]
    pub category_id: Option<i64>,
}

/// Query parameters for listing todos, e.g. `?category_id=2&completed=false`.
///
/// A missing parameter means "do not filter on this".
#[derive(Debug, Deserialize)]
pub struct TodoFilter {
    /// Only todos in this category.
    pub category_id: Option<i64>,
    /// Only finished (`true`) or unfinished (`false`) todos.
    pub completed: Option<bool>,
}

/// Request body for a partial update: only the fields that are present change.
///
/// Unknown fields are rejected, so a typo such as `"complete"` gives an error
/// instead of being silently ignored.
#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct TodoPatch {
    /// New title, 1–200 characters after spaces around it are trimmed.
    #[validate(length(min = 1, max = 200))]
    pub title: Option<String>,
    /// Marks the todo as finished or not.
    pub completed: Option<bool>,
    /// Moves the todo to this category, which must exist.
    pub category_id: Option<i64>,
}

/// Nests the flat category columns into a [`TodoCategory`].
impl From<Todo> for TodoResponse {
    fn from(row: Todo) -> Self {
        Self {
            id: row.id,
            title: row.title,
            completed: row.completed,
            category: TodoCategory {
                id: row.category_id,
                name: row.category_name,
            },
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
