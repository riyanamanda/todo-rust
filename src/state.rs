use sqlx::PgPool;

use crate::domain::{
    category::{repository::PgCategoryRepository, service::CategoryService},
    todo::{repository::PgTodoRepository, service::TodoService},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub categories: CategoryService<PgCategoryRepository>,
    pub todos: TodoService<PgTodoRepository>,
}
