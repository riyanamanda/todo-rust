//! Rules for todos: input cleanup, validation, paging and error messages.

use validator::Validate;

use crate::{
    error::AppError,
    pagination::{Page, Pagination},
};

use super::model::{TodoFilter, TodoInput, TodoPatch, TodoResponse};
use super::repository::{TodoRepoError, TodoRepository};

/// Todo use cases, on top of a [`TodoRepository`].
///
/// Generic over the repository, so tests can pass an in-memory fake
/// instead of Postgres.
#[derive(Clone)]
pub struct TodoService<R> {
    repo: R,
}

impl<R: TodoRepository> TodoService<R> {
    /// Creates a service that keeps its todos in `repo`.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Returns one page of the todos that match `filter`.
    ///
    /// The page and the total count are queried at the same time.
    ///
    /// # Errors
    ///
    /// - [`AppError::Validation`] when `page` or `per_page` is out of range.
    /// - [`AppError::Database`] when a query fails.
    pub async fn list(
        &self,
        filter: TodoFilter,
        pagination: Pagination,
    ) -> Result<Page<TodoResponse>, AppError> {
        pagination.validate()?;

        let (rows, total) = tokio::try_join!(
            self.repo.find_all(
                filter.category_id,
                filter.completed,
                pagination.per_page,
                pagination.offset(),
            ),
            self.repo.count(filter.category_id, filter.completed)
        )?;
        let todos: Vec<TodoResponse> = rows.into_iter().map(TodoResponse::from).collect();

        Ok(Page::new(todos, &pagination, total))
    }

    /// Returns the todo with this `id`.
    ///
    /// # Errors
    ///
    /// - [`AppError::NotFound`] when no todo has this `id`.
    /// - [`AppError::Database`] when the query fails.
    pub async fn get(&self, id: i64) -> Result<TodoResponse, AppError> {
        match self.repo.find_by_id(id).await? {
            Some(todo) => Ok(todo.into()),
            None => Err(todo_not_found(id)),
        }
    }

    /// Creates a todo after trimming and checking its title.
    ///
    /// # Errors
    ///
    /// - [`AppError::Validation`] when a field is missing, the title is empty
    ///   or longer than 200 characters, or the category does not exist.
    /// - [`AppError::Database`] when the query fails.
    pub async fn create(&self, input: TodoInput) -> Result<TodoResponse, AppError> {
        let input = validate_input(input)?;
        let todo = self.repo.create(&input.title, input.category_id).await?;
        Ok(todo.into())
    }

    /// Changes only the fields that are `Some` in `input`.
    ///
    /// # Errors
    ///
    /// - [`AppError::Validation`] when the new title is empty or longer than
    ///   200 characters, or the new category does not exist.
    /// - [`AppError::NotFound`] when no todo has this `id`.
    /// - [`AppError::Database`] when the query fails.
    pub async fn update(&self, id: i64, input: TodoPatch) -> Result<TodoResponse, AppError> {
        let input = validate_patch(input)?;

        let todo = self
            .repo
            .update(
                id,
                input.title.as_deref(),
                input.completed,
                input.category_id,
            )
            .await?;

        match todo {
            Some(todo) => Ok(todo.into()),
            None => Err(todo_not_found(id)),
        }
    }

    /// Deletes the todo with this `id`.
    ///
    /// # Errors
    ///
    /// - [`AppError::NotFound`] when no todo has this `id`.
    /// - [`AppError::Database`] when the query fails.
    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        if self.repo.delete(id).await? {
            Ok(())
        } else {
            Err(todo_not_found(id))
        }
    }
}

/// Turns repository errors into API errors with a message for the client.
impl From<TodoRepoError> for AppError {
    fn from(err: TodoRepoError) -> Self {
        match err {
            TodoRepoError::UnknownCategory(category_id) => unknown_category(category_id),
            TodoRepoError::Database(err) => err.into(),
        }
    }
}

/// A [`TodoInput`] that passed validation: every field is there and the
/// title is trimmed.
struct ValidTodoInput {
    title: String,
    category_id: i64,
}

/// Trims the title, then checks the rules on [`TodoInput`].
fn validate_input(mut input: TodoInput) -> Result<ValidTodoInput, AppError> {
    input.title = input.title.map(|title| title.trim().to_string());
    input.validate()?;

    Ok(ValidTodoInput {
        title: input.title.expect("`required` rejects a missing title"),
        category_id: input
            .category_id
            .expect("`required` rejects a missing category_id"),
    })
}

/// Trims the title if there is one, then checks the rules on [`TodoPatch`].
fn validate_patch(mut input: TodoPatch) -> Result<TodoPatch, AppError> {
    input.title = input.title.map(|title| title.trim().to_string());
    input.validate()?;

    Ok(input)
}

/// Builds the 404 error for a missing todo.
fn todo_not_found(id: i64) -> AppError {
    AppError::NotFound(format!("todo {id} not found"))
}

/// Builds the 400 error for a category id that does not exist.
fn unknown_category(category_id: i64) -> AppError {
    AppError::invalid_field(
        "category_id",
        "not_found",
        format!("category {category_id} does not exist"),
    )
}

#[cfg(test)]
mod tests;
