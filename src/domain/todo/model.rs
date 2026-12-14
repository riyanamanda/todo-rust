use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::category::model::Category;

#[derive(Debug, Serialize)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    pub category_id: i64,
    pub category_name: String,
}

#[derive(Serialize)]
pub struct TodoResponse {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    pub category: Category,
}

#[derive(Debug, Deserialize, Validate)]
pub struct TodoInput {
    #[validate(length(min = 1, max = 200, message = "must be 1-200 characters"))]
    pub title: String,
    pub category_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct TodoFilter {
    pub category_id: Option<i64>,
    pub completed: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct TodoPatch {
    #[validate(length(min = 1, max = 200, message = "must be 1-200 characters"))]
    pub title: Option<String>,
    pub completed: Option<bool>,
    pub category_id: Option<i64>,
}

impl From<Todo> for TodoResponse {
    fn from(row: Todo) -> Self {
        Self {
            id: row.id,
            title: row.title,
            completed: row.completed,
            category: Category {
                id: row.category_id,
                name: row.category_name,
            },
        }
    }
}
