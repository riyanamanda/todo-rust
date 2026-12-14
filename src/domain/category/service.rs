use validator::Validate;

use crate::{
    db::{is_foreign_key_violation, is_unique_violation},
    error::AppError,
};

use super::model::{Category, CategoryInput};
use super::repository::CategoryRepository;

#[derive(Clone)]
pub struct CategoryService {
    repo: CategoryRepository,
}

impl CategoryService {
    pub fn new(repo: CategoryRepository) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Category>, AppError> {
        let categories = self.repo.find_all().await?;
        Ok(categories)
    }

    pub async fn get(&self, id: i64) -> Result<Category, AppError> {
        match self.repo.find_by_id(id).await? {
            Some(category) => Ok(category),
            None => Err(category_not_found(id)),
        }
    }

    pub async fn create(&self, input: CategoryInput) -> Result<Category, AppError> {
        let input = validate_input(input)?;

        match self.repo.create(&input.name).await {
            Ok(category) => Ok(category),
            Err(err) if is_unique_violation(&err) => Err(name_taken(&input.name)),
            Err(err) => Err(err.into()),
        }
    }

    pub async fn update(&self, id: i64, input: CategoryInput) -> Result<Category, AppError> {
        let input = validate_input(input)?;

        match self.repo.update(id, &input.name).await {
            Ok(Some(category)) => Ok(category),
            Ok(None) => Err(category_not_found(id)),
            Err(err) if is_unique_violation(&err) => Err(name_taken(&input.name)),
            Err(err) => Err(err.into()),
        }
    }

    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        match self.repo.delete(id).await {
            Ok(true) => Ok(()),
            Ok(false) => Err(category_not_found(id)),
            Err(err) if is_foreign_key_violation(&err) => Err(category_in_use(id)),
            Err(err) => Err(err.into()),
        }
    }
}

fn validate_input(mut input: CategoryInput) -> Result<CategoryInput, AppError> {
    input.name = input.name.trim().to_string();
    input.validate()?;

    Ok(input)
}

fn category_not_found(id: i64) -> AppError {
    AppError::NotFound(format!("category {id} not found"))
}

fn name_taken(name: &str) -> AppError {
    AppError::Conflict(format!("category `{name}` already exists"))
}

fn category_in_use(id: i64) -> AppError {
    AppError::Conflict(format!("category {id} is still used by todos"))
}

#[cfg(test)]
mod tests;
