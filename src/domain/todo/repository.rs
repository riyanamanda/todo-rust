use sqlx::PgPool;

use super::model::Todo;

#[derive(Clone)]
pub struct TodoRepository {
    db: PgPool,
}

impl TodoRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn find_all(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Todo>, sqlx::Error> {
        sqlx::query_as!(
            Todo,
            r#"
                SELECT
                    td.id,
                    td.title,
                    td.completed,
                    cat.id AS category_id,
                    cat.name AS category_name,
                    td.created_at,
                    td.updated_at
                FROM todos td
                JOIN categories cat
                    ON cat.id = td.category_id
                WHERE ($1::BIGINT IS NULL OR td.category_id = $1)
                    AND ($2::BOOLEAN IS NULL OR td.completed = $2)
                ORDER BY td.id
                LIMIT $3
                OFFSET $4
            "#,
            category_id,
            completed,
            limit,
            offset
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn count(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
    ) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"
                SELECT COUNT(*) AS "total!"
                FROM todos td
                WHERE ($1::BIGINT IS NULL OR td.category_id = $1)
                    AND ($2::BOOLEAN IS NULL OR td.completed = $2)
            "#,
            category_id,
            completed
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn create(&self, title: &str, category_id: i64) -> Result<Todo, sqlx::Error> {
        sqlx::query_as!(
            Todo,
            r#"
                WITH inserted AS (
                    INSERT INTO todos (title, category_id)
                    VALUES ($1, $2)
                    RETURNING id, title, completed, category_id, created_at, updated_at
                )
                SELECT
                    ins.id,
                    ins.title,
                    ins.completed,
                    cat.id AS category_id,
                    cat.name AS category_name,
                    ins.created_at,
                    ins.updated_at
                FROM inserted ins
                JOIN categories cat
                    ON cat.id = ins.category_id
            "#,
            title,
            category_id
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<Todo>, sqlx::Error> {
        sqlx::query_as!(
            Todo,
            r#"
                SELECT
                    td.id,
                    td.title,
                    td.completed,
                    cat.id AS category_id,
                    cat.name AS category_name,
                    td.created_at,
                    td.updated_at
                FROM todos td
                JOIN categories cat
                    ON cat.id = td.category_id
                WHERE td.id = $1
            "#,
            id
        )
        .fetch_optional(&self.db)
        .await
    }

    pub async fn update(
        &self,
        id: i64,
        title: Option<&str>,
        completed: Option<bool>,
        category_id: Option<i64>,
    ) -> Result<Option<Todo>, sqlx::Error> {
        sqlx::query_as!(
            Todo,
            r#"
                WITH updated AS (
                    UPDATE todos
                    SET
                        title = COALESCE($2, title),
                        completed = COALESCE($3, completed),
                        category_id = COALESCE($4, category_id),
                        updated_at = NOW()
                    WHERE id = $1
                    RETURNING id, title, completed, category_id, created_at, updated_at
                )
                SELECT
                    upd.id,
                    upd.title,
                    upd.completed,
                    cat.id AS category_id,
                    cat.name AS category_name,
                    upd.created_at,
                    upd.updated_at
                FROM updated upd
                JOIN categories cat
                    ON cat.id = upd.category_id
            "#,
            id,
            title,
            completed,
            category_id
        )
        .fetch_optional(&self.db)
        .await
    }

    pub async fn delete(&self, id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!(
            r#"
                DELETE FROM todos
                WHERE id = $1
            "#,
            id
        )
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
