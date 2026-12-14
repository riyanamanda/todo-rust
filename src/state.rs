use sqlx::PgPool;

use crate::domain::{category::service::CategoryService, todo::service::TodoService};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub categories: CategoryService,
    pub todos: TodoService,
}
