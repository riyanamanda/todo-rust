//! Storage for todos: the [`TodoRepository`] trait and its Postgres version.

use sqlx::PgPool;

use crate::db::is_foreign_key_violation;

use super::model::Todo;

/// Why a todo query failed, in terms the service can act on.
#[derive(Debug)]
pub enum TodoRepoError {
    /// No category has this id.
    UnknownCategory(i64),
    /// Anything else from the database, e.g. a lost connection.
    Database(sqlx::Error),
}

/// Reads and writes todos, each joined with its category's name.
///
/// The service depends on this trait instead of on Postgres, so its tests
/// can use an in-memory fake.
pub trait TodoRepository {
    /// Returns up to `limit` todos after skipping `offset`, ordered by id.
    ///
    /// A filter that is `None` matches every todo.
    async fn find_all(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Todo>, TodoRepoError>;

    /// Counts the todos that match the same filters as [`find_all`](Self::find_all).
    async fn count(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
    ) -> Result<i64, TodoRepoError>;

    /// Inserts a todo and returns it.
    ///
    /// Fails with [`TodoRepoError::UnknownCategory`] if the category does not exist.
    async fn create(&self, title: &str, category_id: i64) -> Result<Todo, TodoRepoError>;

    /// Returns the todo with this `id`, or `None` if there is none.
    async fn find_by_id(&self, id: i64) -> Result<Option<Todo>, TodoRepoError>;

    /// Changes only the fields that are `Some`, or returns `None` if no todo
    /// has this `id`.
    ///
    /// Fails with [`TodoRepoError::UnknownCategory`] if the new category does
    /// not exist.
    async fn update(
        &self,
        id: i64,
        title: Option<&str>,
        completed: Option<bool>,
        category_id: Option<i64>,
    ) -> Result<Option<Todo>, TodoRepoError>;

    /// Deletes a todo, or returns `false` if no todo has this `id`.
    async fn delete(&self, id: i64) -> Result<bool, TodoRepoError>;
}

/// [`TodoRepository`] backed by the `todos` and `categories` tables in Postgres.
#[derive(Clone)]
pub struct PgTodoRepository {
    db: PgPool,
}

impl PgTodoRepository {
    /// Creates a repository that runs its queries on `db`.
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

/// Turns a foreign key violation into [`TodoRepoError::UnknownCategory`].
///
/// `category_id` is the only foreign key in `todos`, so a violation always
/// means the category does not exist. Any other error stays
/// [`TodoRepoError::Database`].
fn unknown_category_or_database(err: sqlx::Error, category_id: i64) -> TodoRepoError {
    if is_foreign_key_violation(&err) {
        TodoRepoError::UnknownCategory(category_id)
    } else {
        TodoRepoError::Database(err)
    }
}
