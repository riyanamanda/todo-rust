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

    pub async fn find_all(&self) -> Result<Vec<Todo>, sqlx::Error> {
        sqlx::query_as!(
            Todo,
            r#"
                SELECT
                    td.id,
                    td.title,
                    td.completed,
                    cat.id AS category_id,
                    cat.name AS category_name
                FROM todos td
                JOIN categories cat
                    ON cat.id = td.category_id
                ORDER BY td.id
            "#
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn create(&self, title: &str, category_id: i64) -> Result<Todo, sqlx::Error> {
        sqlx::query_as!(
            Todo,
            r#"
                WITH inserted AS (
                    INSERT INTO todos (title, category_id)
                    VALUES ($1, $2)
                    RETURNING id, title, completed, category_id
                )
                SELECT
                    ins.id,
                    ins.title,
                    ins.completed,
                    cat.id AS category_id,
                    cat.name AS category_name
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
                    cat.name AS category_name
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
}
