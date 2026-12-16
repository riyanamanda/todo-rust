use chrono::Utc;

use super::*;
use crate::domain::todo::model::Todo;

fn input(title: &str) -> TodoInput {
    TodoInput {
        title: Some(title.to_string()),
        category_id: Some(1),
    }
}

#[test]
fn accepts_a_title_of_exactly_200_characters() {
    let result = validate_input(input(&"a".repeat(200)));

    assert!(result.is_ok());
}

#[test]
fn rejects_a_title_longer_than_200_characters() {
    let result = validate_input(input(&"a".repeat(201)));

    assert!(matches!(result, Err(AppError::Validation { .. })));
}

#[test]
fn reports_every_missing_field_as_required() {
    let result = validate_input(TodoInput {
        title: None,
        category_id: None,
    });

    let Err(AppError::Validation { details, .. }) = result else {
        panic!("expected a validation error");
    };
    assert_eq!(details["title"].code, "required");
    assert_eq!(details["category_id"].code, "required");
}

// a todo repository that keeps its data in memory instead of postgres
#[derive(Default)]
struct FakeRepo {
    // todos that already exist in the fake database
    existing: Vec<Todo>,
    // ids of the categories that exist in the fake database
    categories: Vec<i64>,
}

impl TodoRepository for FakeRepo {
    async fn find_all(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Todo>, TodoRepoError> {
        let todos = self
            .existing
            .iter()
            .filter(|todo| matches_filter(todo, category_id, completed))
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect();
        Ok(todos)
    }

    async fn count(
        &self,
        category_id: Option<i64>,
        completed: Option<bool>,
    ) -> Result<i64, TodoRepoError> {
        let total = self
            .existing
            .iter()
            .filter(|todo| matches_filter(todo, category_id, completed))
            .count();
        Ok(total as i64)
    }

    async fn create(&self, title: &str, category_id: i64) -> Result<Todo, TodoRepoError> {
        if !self.categories.contains(&category_id) {
            return Err(TodoRepoError::UnknownCategory(category_id));
        }
        Ok(todo(1, title, category_id))
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Todo>, TodoRepoError> {
        Ok(self.existing.iter().find(|todo| todo.id == id).cloned())
    }

    async fn update(
        &self,
        id: i64,
        title: Option<&str>,
        completed: Option<bool>,
        category_id: Option<i64>,
    ) -> Result<Option<Todo>, TodoRepoError> {
        if let Some(category_id) = category_id
            && !self.categories.contains(&category_id)
        {
            return Err(TodoRepoError::UnknownCategory(category_id));
        }

        let Some(found) = self.existing.iter().find(|todo| todo.id == id) else {
            return Ok(None);
        };

        // same as COALESCE: keep the old value when a field is not sent
        let mut todo = found.clone();
        if let Some(title) = title {
            todo.title = title.to_string();
        }
        if let Some(completed) = completed {
            todo.completed = completed;
        }
        if let Some(category_id) = category_id {
            todo.category_id = category_id;
        }
        Ok(Some(todo))
    }

    async fn delete(&self, id: i64) -> Result<bool, TodoRepoError> {
        Ok(self.existing.iter().any(|todo| todo.id == id))
    }
}

fn matches_filter(todo: &Todo, category_id: Option<i64>, completed: Option<bool>) -> bool {
    category_id.is_none_or(|id| todo.category_id == id)
        && completed.is_none_or(|done| todo.completed == done)
}

fn todo(id: i64, title: &str, category_id: i64) -> Todo {
    Todo {
        id,
        title: title.to_string(),
        completed: false,
        category_id,
        category_name: format!("category {category_id}"),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

fn patch_category(category_id: i64) -> TodoPatch {
    TodoPatch {
        title: None,
        completed: None,
        category_id: Some(category_id),
    }
}

#[tokio::test]
async fn create_rejects_an_unknown_category() {
    let service = TodoService::new(FakeRepo::default());

    let result = service.create(input("Learn Rust")).await;

    assert!(matches!(result, Err(AppError::Validation { .. })));
}

#[tokio::test]
async fn update_rejects_an_unknown_category() {
    let repo = FakeRepo {
        existing: vec![todo(1, "Learn Rust", 1)],
        categories: vec![1],
    };
    let service = TodoService::new(repo);

    let result = service.update(1, patch_category(2)).await;

    assert!(matches!(result, Err(AppError::Validation { .. })));
}

#[tokio::test]
async fn update_returns_not_found_for_an_unknown_id() {
    let repo = FakeRepo {
        categories: vec![1],
        ..Default::default()
    };
    let service = TodoService::new(repo);

    let result = service.update(1, patch_category(1)).await;

    assert!(matches!(result, Err(AppError::NotFound(_))));
}

#[tokio::test]
async fn list_counts_every_matching_todo_not_just_one_page() {
    let repo = FakeRepo {
        existing: vec![
            todo(1, "Learn Rust", 1),
            todo(2, "Learn Axum", 1),
            todo(3, "Learn SQLx", 1),
        ],
        categories: vec![1],
    };
    let service = TodoService::new(repo);
    let filter = TodoFilter {
        category_id: None,
        completed: None,
    };
    let pagination = Pagination {
        page: 1,
        per_page: 2,
    };

    let page = service.list(filter, pagination).await.unwrap();

    assert_eq!(page.data.len(), 2);
    assert_eq!(page.meta.total, 3);
    assert_eq!(page.meta.total_pages, 2);
}
