use validator::Validate;

use crate::{
    error::AppError,
    pagination::{Page, Pagination},
};

use super::model::{TodoFilter, TodoInput, TodoPatch, TodoResponse};
use super::repository::{TodoRepoError, TodoRepository};

#[derive(Clone)]
pub struct TodoService<R> {
    repo: R,
}

impl<R: TodoRepository> TodoService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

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

    pub async fn get(&self, id: i64) -> Result<TodoResponse, AppError> {
        match self.repo.find_by_id(id).await? {
            Some(todo) => Ok(todo.into()),
            None => Err(todo_not_found(id)),
        }
    }

    pub async fn create(&self, input: TodoInput) -> Result<TodoResponse, AppError> {
        let input = validate_input(input)?;
        let todo = self.repo.create(&input.title, input.category_id).await?;
        Ok(todo.into())
    }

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

    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        if self.repo.delete(id).await? {
            Ok(())
        } else {
            Err(todo_not_found(id))
        }
    }
}

impl From<TodoRepoError> for AppError {
    fn from(err: TodoRepoError) -> Self {
        match err {
            TodoRepoError::UnknownCategory(category_id) => unknown_category(category_id),
            TodoRepoError::Database(err) => err.into(),
        }
    }
}

fn validate_input(mut input: TodoInput) -> Result<TodoInput, AppError> {
    input.title = input.title.trim().to_string();
    input.validate()?;

    Ok(input)
}

fn validate_patch(mut input: TodoPatch) -> Result<TodoPatch, AppError> {
    input.title = input.title.map(|title| title.trim().to_string());
    input.validate()?;

    Ok(input)
}

fn todo_not_found(id: i64) -> AppError {
    AppError::NotFound(format!("todo {id} not found"))
}

fn unknown_category(category_id: i64) -> AppError {
    AppError::Validation(format!("category {category_id} does not exist"))
}

#[cfg(test)]
mod tests;
