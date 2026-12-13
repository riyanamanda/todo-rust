use crate::{db::is_foreign_key_violation, error::AppError};
use validator::Validate;

use super::model::{TodoInput, TodoResponse};
use super::repository::TodoRepository;

#[derive(Clone)]
pub struct TodoService {
    repo: TodoRepository,
}

impl TodoService {
    pub fn new(repo: TodoRepository) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<TodoResponse>, AppError> {
        let rows = self.repo.find_all().await?;
        let todos: Vec<TodoResponse> = rows.into_iter().map(TodoResponse::from).collect();

        Ok(todos)
    }

    pub async fn create(&self, input: TodoInput) -> Result<TodoResponse, AppError> {
        let input = validate_input(input)?;

        match self.repo.create(&input.title, input.category_id).await {
            Ok(todo) => Ok(todo.into()),
            Err(err) if is_foreign_key_violation(&err) => Err(AppError::Validation(format!(
                "category {} does not exist",
                input.category_id
            ))),
            Err(err) => Err(err.into()),
        }
    }

    pub async fn get(&self, id: i64) -> Result<TodoResponse, AppError> {
        match self.repo.find_by_id(id).await? {
            Some(todo) => Ok(todo.into()),
            None => Err(AppError::NotFound(format!("todo {id} not found"))),
        }
    }
}

fn validate_input(mut input: TodoInput) -> Result<TodoInput, AppError> {
    input.title = input.title.trim().to_string();
    input.validate()?;

    Ok(input)
}

#[cfg(test)]
mod tests;
