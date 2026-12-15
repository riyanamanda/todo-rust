//! Data shared by all handlers.

use sqlx::PgPool;

use crate::domain::{
    category::{repository::PgCategoryRepository, service::CategoryService},
    todo::{repository::PgTodoRepository, service::TodoService},
};

/// Everything a handler can reach through axum's `State` extractor.
///
/// axum clones it for every request. That is cheap: the pool and the
/// services only hold handles to data shared by all clones.
#[derive(Clone)]
pub struct AppState {
    /// Connection pool, used directly by the health check.
    pub db: PgPool,
    /// Category use cases.
    pub categories: CategoryService<PgCategoryRepository>,
    /// Todo use cases.
    pub todos: TodoService<PgTodoRepository>,
}
