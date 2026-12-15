//! Storage for categories: the [`CategoryRepository`] trait and its Postgres version.

use sqlx::PgPool;

use crate::db::{is_foreign_key_violation, is_unique_violation};

use super::model::Category;

/// Why a category query failed, in terms the service can act on.
#[derive(Debug)]
pub enum CategoryRepoError {
    /// Another category already uses this name.
    NameTaken(String),
    /// Todos still use the category with this id.
    InUse(i64),
    /// Anything else from the database, e.g. a lost connection.
    Database(sqlx::Error),
}

/// Reads and writes categories.
///
/// The service depends on this trait instead of on Postgres, so its tests
/// can use an in-memory fake.
pub trait CategoryRepository {
    /// Returns every category, ordered by id.
    async fn find_all(&self) -> Result<Vec<Category>, CategoryRepoError>;

    /// Returns the category with this `id`, or `None` if there is none.
    async fn find_by_id(&self, id: i64) -> Result<Option<Category>, CategoryRepoError>;

    /// Inserts a category and returns it.
    ///
    /// Fails with [`CategoryRepoError::NameTaken`] if the name is already used.
    async fn create(&self, name: &str) -> Result<Category, CategoryRepoError>;

    /// Renames a category, or returns `None` if no category has this `id`.
    ///
    /// Fails with [`CategoryRepoError::NameTaken`] if the name is already used.
    async fn update(&self, id: i64, name: &str) -> Result<Option<Category>, CategoryRepoError>;

    /// Deletes a category, or returns `false` if no category has this `id`.
    ///
    /// Fails with [`CategoryRepoError::InUse`] if todos still use it.
    async fn delete(&self, id: i64) -> Result<bool, CategoryRepoError>;
}

/// [`CategoryRepository`] backed by the `categories` table in Postgres.
#[derive(Clone)]
pub struct PgCategoryRepository {
    db: PgPool,
}

impl PgCategoryRepository {
    /// Creates a repository that runs its queries on `db`.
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

/// Turns a unique violation into [`CategoryRepoError::NameTaken`].
///
/// The name is the only unique column in `categories`, so a unique violation
/// always means a duplicate name. Any other error stays
/// [`CategoryRepoError::Database`].
fn name_taken_or_database(err: sqlx::Error, name: &str) -> CategoryRepoError {
    if is_unique_violation(&err) {
        CategoryRepoError::NameTaken(name.to_string())
    } else {
        CategoryRepoError::Database(err)
    }
}
