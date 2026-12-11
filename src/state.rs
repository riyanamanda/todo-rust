use sqlx::PgPool;

use crate::category::service::CategoryService;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub categories: CategoryService,
}
