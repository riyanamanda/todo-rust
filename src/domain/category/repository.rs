use sqlx::PgPool;

use crate::db::{is_foreign_key_violation, is_unique_violation};

use super::model::Category;

#[derive(Debug)]
pub enum CategoryRepoError {
    // another category already uses this name
    NameTaken(String),
    // todos still use the category with this id
    InUse(i64),
    // anything else from the database, e.g. a lost connection
    Database(sqlx::Error),
}

pub trait CategoryRepository {
    async fn find_all(&self) -> Result<Vec<Category>, CategoryRepoError>;
    async fn find_by_id(&self, id: i64) -> Result<Option<Category>, CategoryRepoError>;
    async fn create(&self, name: &str) -> Result<Category, CategoryRepoError>;
    async fn update(&self, id: i64, name: &str) -> Result<Option<Category>, CategoryRepoError>;
    async fn delete(&self, id: i64) -> Result<bool, CategoryRepoError>;
}

#[derive(Clone)]
pub struct PgCategoryRepository {
    db: PgPool,
}

impl PgCategoryRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

impl CategoryRepository for PgCategoryRepository {
    async fn find_all(&self) -> Result<Vec<Category>, CategoryRepoError> {
        sqlx::query_as!(
            Category,
            r#"
                SELECT id, name, created_at, updated_at
                FROM categories
                ORDER BY id
            "#
        )
        .fetch_all(&self.db)
        .await
        .map_err(CategoryRepoError::Database)
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Category>, CategoryRepoError> {
        sqlx::query_as!(
            Category,
            r#"
                SELECT id, name, created_at, updated_at
                FROM categories
                WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.db)
        .await
        .map_err(CategoryRepoError::Database)
    }

    async fn create(&self, name: &str) -> Result<Category, CategoryRepoError> {
        sqlx::query_as!(
            Category,
            r#"
                INSERT INTO categories (name)
                VALUES ($1)
                RETURNING id, name, created_at, updated_at
            "#,
            name
        )
        .fetch_one(&self.db)
        .await
        .map_err(|err| name_taken_or_database(err, name))
    }

    async fn update(&self, id: i64, name: &str) -> Result<Option<Category>, CategoryRepoError> {
        sqlx::query_as!(
            Category,
            r#"
                UPDATE categories
                SET name = $1, updated_at = NOW()
                WHERE id = $2
                RETURNING id, name, created_at, updated_at
            "#,
            name,
            id
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|err| name_taken_or_database(err, name))
    }

    async fn delete(&self, id: i64) -> Result<bool, CategoryRepoError> {
        let result = sqlx::query!(
            r#"
                DELETE FROM categories
                WHERE id = $1
            "#,
            id
        )
        .execute(&self.db)
        .await
        .map_err(|err| {
            if is_foreign_key_violation(&err) {
                CategoryRepoError::InUse(id)
            } else {
                CategoryRepoError::Database(err)
            }
        })?;

        Ok(result.rows_affected() > 0)
    }
}

// the name is the only unique column in categories
fn name_taken_or_database(err: sqlx::Error, name: &str) -> CategoryRepoError {
    if is_unique_violation(&err) {
        CategoryRepoError::NameTaken(name.to_string())
    } else {
        CategoryRepoError::Database(err)
    }
}
