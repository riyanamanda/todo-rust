use chrono::Utc;

use super::*;

fn input(name: &str) -> CategoryInput {
    CategoryInput {
        name: Some(name.to_string()),
    }
}

#[test]
fn trims_spaces_around_the_name() {
    let result = validate_input(input("  Belajar  ")).unwrap();

    assert_eq!(result.name, "Belajar");
}

#[test]
fn rejects_a_blank_name() {
    let result = validate_input(input("   "));

    assert!(matches!(result, Err(AppError::Validation { .. })));
}

#[test]
fn reports_a_missing_name_as_required() {
    let result = validate_input(CategoryInput { name: None });

    let Err(AppError::Validation { details, .. }) = result else {
        panic!("expected a validation error");
    };
    assert_eq!(details["name"].code, "required");
}

#[test]
fn rejects_a_name_longer_than_50_characters() {
    let result = validate_input(input(&"a".repeat(51)));

    assert!(matches!(result, Err(AppError::Validation { .. })));
}

#[test]
fn counts_characters_not_bytes() {
    // "é" takes 2 bytes: this name is 100 bytes but only 50 characters
    let result = validate_input(input(&"é".repeat(50)));

    assert!(result.is_ok());
}

// a category repository that keeps its data in memory instead of postgres
#[derive(Default)]
struct FakeRepo {
    // categories that already exist in the fake database
    existing: Vec<Category>,
    // ids of categories that todos still use
    in_use: Vec<i64>,
}

impl CategoryRepository for FakeRepo {
    async fn find_all(&self) -> Result<Vec<Category>, CategoryRepoError> {
        Ok(self.existing.clone())
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Category>, CategoryRepoError> {
        Ok(self.existing.iter().find(|c| c.id == id).cloned())
    }

    async fn create(&self, name: &str) -> Result<Category, CategoryRepoError> {
        if self.existing.iter().any(|c| c.name == name) {
            return Err(CategoryRepoError::NameTaken(name.to_string()));
        }
        Ok(category(1, name))
    }

    async fn update(&self, id: i64, name: &str) -> Result<Option<Category>, CategoryRepoError> {
        if self.existing.iter().any(|c| c.name == name && c.id != id) {
            return Err(CategoryRepoError::NameTaken(name.to_string()));
        }
        let found = self.existing.iter().any(|c| c.id == id);
        Ok(found.then(|| category(id, name)))
    }

    async fn delete(&self, id: i64) -> Result<bool, CategoryRepoError> {
        if self.in_use.contains(&id) {
            return Err(CategoryRepoError::InUse(id));
        }
        Ok(self.existing.iter().any(|c| c.id == id))
    }
}

fn category(id: i64, name: &str) -> Category {
    Category {
        id,
        name: name.to_string(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[tokio::test]
async fn get_returns_not_found_for_an_unknown_id() {
    let service = CategoryService::new(FakeRepo::default());

    let result = service.get(1).await;

    assert!(matches!(result, Err(AppError::NotFound(_))));
}

#[tokio::test]
async fn create_saves_the_trimmed_name() {
    let service = CategoryService::new(FakeRepo::default());

    let category = service.create(input("  Belajar  ")).await.unwrap();

    assert_eq!(category.name, "Belajar");
}

#[tokio::test]
async fn create_returns_conflict_when_the_name_is_taken() {
    let repo = FakeRepo {
        existing: vec![category(1, "Belajar")],
        ..Default::default()
    };
    let service = CategoryService::new(repo);

    let result = service.create(input("Belajar")).await;

    assert!(matches!(result, Err(AppError::Conflict(_))));
}

#[tokio::test]
async fn delete_returns_conflict_when_todos_still_use_the_category() {
    let repo = FakeRepo {
        existing: vec![category(1, "Belajar")],
        in_use: vec![1],
    };
    let service = CategoryService::new(repo);

    let result = service.delete(1).await;

    assert!(matches!(result, Err(AppError::Conflict(_))));
}
