use sqlx::PgPool;

use crate::db::is_foreign_key_violation;

use super::model::Todo;

#[derive(Debug)]
pub enum TodoRepoError {
    // no category has this id
    UnknownCategory(i64),
    // anything else from the database, e.g. a lost connection
    Database(sqlx::Error),
}

pub trait TodoRepository {
    async fn find_all(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Todo>, TodoRepoError>;
    async fn count(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
    ) -> Result<i64, TodoRepoError>;
    async fn create(&self, title: &str, category_id: i64) -> Result<Todo, TodoRepoError>;
    async fn find_by_id(&self, id: i64) -> Result<Option<Todo>, TodoRepoError>;
    async fn update(
        &self,
        id: i64,
        title: Option<&str>,
        completed: Option<bool>,
        category_id: Option<i64>,
    ) -> Result<Option<Todo>, TodoRepoError>;
    async fn delete(&self, id: i64) -> Result<bool, TodoRepoError>;
}

#[derive(Clone)]
pub struct PgTodoRepository {
    db: PgPool,
}

impl PgTodoRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

impl TodoRepository for PgTodoRepository {
    async fn find_all(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Todo>, TodoRepoError> {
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
        .map_err(TodoRepoError::Database)
    }

    async fn count(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
    ) -> Result<i64, TodoRepoError> {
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
        .map_err(TodoRepoError::Database)
    }

    async fn create(&self, title: &str, category_id: i64) -> Result<Todo, TodoRepoError> {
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
        .map_err(|err| unknown_category_or_database(err, category_id))
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Todo>, TodoRepoError> {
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
        .map_err(TodoRepoError::Database)
    }

    async fn update(
        &self,
        id: i64,
        title: Option<&str>,
        completed: Option<bool>,
        category_id: Option<i64>,
    ) -> Result<Option<Todo>, TodoRepoError> {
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
        .map_err(|err| match category_id {
            // only a new category_id can break the foreign key
            Some(category_id) => unknown_category_or_database(err, category_id),
            None => TodoRepoError::Database(err),
        })
    }

    async fn delete(&self, id: i64) -> Result<bool, TodoRepoError> {
        let result = sqlx::query!(
            r#"
                DELETE FROM todos
                WHERE id = $1
            "#,
            id
        )
        .execute(&self.db)
        .await
        .map_err(TodoRepoError::Database)?;

        Ok(result.rows_affected() > 0)
    }
}

// category_id is the only foreign key in todos
fn unknown_category_or_database(err: sqlx::Error, category_id: i64) -> TodoRepoError {
    if is_foreign_key_violation(&err) {
        TodoRepoError::UnknownCategory(category_id)
    } else {
        TodoRepoError::Database(err)
    }
}
