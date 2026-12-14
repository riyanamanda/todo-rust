use sqlx::PgPool;

use super::model::Category;

#[derive(Clone)]
pub struct CategoryRepository {
    db: PgPool,
}

impl CategoryRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn find_all(&self) -> Result<Vec<Category>, sqlx::Error> {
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
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<Category>, sqlx::Error> {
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
    }

    pub async fn create(&self, name: &str) -> Result<Category, sqlx::Error> {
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
    }

    pub async fn update(&self, id: i64, name: &str) -> Result<Option<Category>, sqlx::Error> {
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
    }

    pub async fn delete(&self, id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!(
            r#"
                DELETE FROM categories
                WHERE id = $1
            "#,
            id
        )
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
