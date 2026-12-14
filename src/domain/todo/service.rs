use validator::Validate;

use crate::{
    db::is_foreign_key_violation,
    error::AppError,
    pagination::{Page, Pagination},
};

use super::model::{TodoFilter, TodoInput, TodoPatch, TodoResponse};
use super::repository::TodoRepository;

#[derive(Clone)]
pub struct TodoService {
    repo: TodoRepository,
}

impl TodoService {
    pub fn new(repo: TodoRepository) -> Self {
        Self { repo }
    }

    pub async fn list(
        &self,
        filter: TodoFilter,
        pagination: Pagination,
    ) -> Result<Page<TodoResponse>, AppError> {
        pagination.validate()?;

        let rows = self
            .repo
            .find_all(
                filter.category_id,
                filter.completed,
                pagination.per_page,
                pagination.offset(),
            )
            .await?;

        let total = self
            .repo
            .count(filter.category_id, filter.completed)
            .await?;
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

        match self.repo.create(&input.title, input.category_id).await {
            Ok(todo) => Ok(todo.into()),
            Err(err) if is_foreign_key_violation(&err) => Err(unknown_category(input.category_id)),
            Err(err) => Err(err.into()),
        }
    }

    pub async fn update(&self, id: i64, input: TodoPatch) -> Result<TodoResponse, AppError> {
        let input = validate_patch(input)?;

        let result = self
            .repo
            .update(
                id,
                input.title.as_deref(),
                input.completed,
                input.category_id,
            )
            .await;

        match result {
            Ok(Some(todo)) => Ok(todo.into()),
            Ok(None) => Err(todo_not_found(id)),
            Err(err) => match input.category_id {
                // only a new category_id can break the foreign key
                Some(category_id) if is_foreign_key_violation(&err) => {
                    Err(unknown_category(category_id))
                }
                _ => Err(err.into()),
            },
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
