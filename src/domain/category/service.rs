use validator::Validate;

use crate::error::AppError;

use super::model::{Category, CategoryInput};
use super::repository::{CategoryRepoError, CategoryRepository};

#[derive(Clone)]
pub struct CategoryService<R> {
    repo: R,
}

impl<R: CategoryRepository> CategoryService<R> {
    pub fn new(repo: R) -> Self {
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
        let category = self.repo.create(&input.name).await?;
        Ok(category)
    }

    pub async fn update(&self, id: i64, input: CategoryInput) -> Result<Category, AppError> {
        let input = validate_input(input)?;

        match self.repo.update(id, &input.name).await? {
            Some(category) => Ok(category),
            None => Err(category_not_found(id)),
        }
    }

    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        if self.repo.delete(id).await? {
            Ok(())
        } else {
            Err(category_not_found(id))
        }
    }
}

impl From<CategoryRepoError> for AppError {
    fn from(err: CategoryRepoError) -> Self {
        match err {
            CategoryRepoError::NameTaken(name) => name_taken(&name),
            CategoryRepoError::InUse(id) => category_in_use(id),
            CategoryRepoError::Database(err) => err.into(),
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
