//! Rules for categories: input cleanup, validation and error messages.

use validator::Validate;

use crate::error::AppError;

use super::model::{Category, CategoryInput};
use super::repository::{CategoryRepoError, CategoryRepository};

/// Category use cases, on top of a [`CategoryRepository`].
///
/// Generic over the repository, so tests can pass an in-memory fake
/// instead of Postgres.
#[derive(Clone)]
pub struct CategoryService<R> {
    repo: R,
}

impl<R: CategoryRepository> CategoryService<R> {
    /// Creates a service that keeps its categories in `repo`.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Returns every category, ordered by id.
    ///
    /// # Errors
    ///
    /// [`AppError::Database`] when the query fails.
    pub async fn list(&self) -> Result<Vec<Category>, AppError> {
        let categories = self.repo.find_all().await?;
        Ok(categories)
    }

    /// Returns the category with this `id`.
    ///
    /// # Errors
    ///
    /// - [`AppError::NotFound`] when no category has this `id`.
    /// - [`AppError::Database`] when the query fails.
    pub async fn get(&self, id: i64) -> Result<Category, AppError> {
        match self.repo.find_by_id(id).await? {
            Some(category) => Ok(category),
            None => Err(category_not_found(id)),
        }
    }

    /// Creates a category after trimming and checking its name.
    ///
    /// # Errors
    ///
    /// - [`AppError::Validation`] when the name is missing, empty or longer
    ///   than 50 characters.
    /// - [`AppError::Conflict`] when another category already has this name.
    /// - [`AppError::Database`] when the query fails.
    pub async fn create(&self, input: CategoryInput) -> Result<Category, AppError> {
        let input = validate_input(input)?;
        let category = self.repo.create(&input.name).await?;
        Ok(category)
    }

    /// Renames the category with this `id`, with the same name rules as
    /// [`create`](Self::create).
    ///
    /// # Errors
    ///
    /// - [`AppError::Validation`] when the name is missing, empty or longer
    ///   than 50 characters.
    /// - [`AppError::NotFound`] when no category has this `id`.
    /// - [`AppError::Conflict`] when another category already has this name.
    /// - [`AppError::Database`] when the query fails.
    pub async fn update(&self, id: i64, input: CategoryInput) -> Result<Category, AppError> {
        let input = validate_input(input)?;

        match self.repo.update(id, &input.name).await? {
            Some(category) => Ok(category),
            None => Err(category_not_found(id)),
        }
    }

    /// Deletes the category with this `id`.
    ///
    /// # Errors
    ///
    /// - [`AppError::NotFound`] when no category has this `id`.
    /// - [`AppError::Conflict`] when todos still use the category.
    /// - [`AppError::Database`] when the query fails.
    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        if self.repo.delete(id).await? {
            Ok(())
        } else {
            Err(category_not_found(id))
        }
    }
}

/// Turns repository errors into API errors with a message for the client.
impl From<CategoryRepoError> for AppError {
    fn from(err: CategoryRepoError) -> Self {
        match err {
            CategoryRepoError::NameTaken(name) => name_taken(&name),
            CategoryRepoError::InUse(id) => category_in_use(id),
            CategoryRepoError::Database(err) => err.into(),
        }
    }
}

/// A [`CategoryInput`] that passed validation: the name is there and
/// trimmed.
struct ValidCategoryInput {
    name: String,
}

/// Trims the name, then checks the rules on [`CategoryInput`].
fn validate_input(mut input: CategoryInput) -> Result<ValidCategoryInput, AppError> {
    input.name = input.name.map(|name| name.trim().to_string());
    input.validate()?;

    Ok(ValidCategoryInput {
        name: input.name.expect("`required` rejects a missing name"),
    })
}

/// Builds the 404 error for a missing category.
fn category_not_found(id: i64) -> AppError {
    AppError::NotFound(format!("category {id} not found"))
}

/// Builds the 409 error for a name another category already has.
fn name_taken(name: &str) -> AppError {
    AppError::Conflict(format!("category `{name}` already exists"))
}

/// Builds the 409 error for deleting a category that todos still use.
fn category_in_use(id: i64) -> AppError {
    AppError::Conflict(format!("category {id} is still used by todos"))
}

#[cfg(test)]
mod tests;
