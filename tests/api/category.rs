use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::helpers::TestApp;

// create a category through the API and return its id
async fn create_category(app: &TestApp, name: &str) -> i64 {
    let (_, body) = app.post("/api/v1/categories", json!({"name": name})).await;

    body["id"].as_i64().unwrap()
}

#[sqlx::test]
async fn create_returns_201_and_the_new_category(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app
        .post("/api/v1/categories", json!({"name": "Education"}))
        .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["name"], "Education");
}

#[sqlx::test]
async fn create_rejects_a_duplicate_name_with_409(db: PgPool) {
    let app = TestApp::new(db);
    app.post("/api/v1/categories", json!({"name": "Education"}))
        .await;

    let (status, body) = app
        .post("/api/v1/categories", json!({"name": "Education"}))
        .await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "category `Education` already exists");
}

#[sqlx::test]
async fn get_unknown_id_return_404(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app.get("/api/v1/categories/999999").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "category 999999 not found");
}

#[sqlx::test]
async fn list_returns_all_categories_ordered_by_id(db: PgPool) {
    let app = TestApp::new(db);
    create_category(&app, "Education").await;
    create_category(&app, "Work").await;

    let (status, body) = app.get("/api/v1/categories").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!([
            {"id": 1, "name": "Education"},
            {"id": 2, "name": "Work"}
        ])
    )
}

#[sqlx::test]
async fn create_rejects_a_blank_name_with_400(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app.post("/api/v1/categories", json!({"name": " "})).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "name: must be 1-50 characters");
}

#[sqlx::test]
async fn update_renames_the_category(db: PgPool) {
    let app = TestApp::new(db);
    let id = create_category(&app, "Education").await;

    let (status, body) = app
        .patch(
            &format!("/api/v1/categories/{id}"),
            json!({"name": "Learning"}),
        )
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["name"], "Learning");
}

#[sqlx::test]
async fn delete_returns_204_and_the_category_is_gone(db: PgPool) {
    let app = TestApp::new(db);
    let id = create_category(&app, "Education").await;

    let (status, _) = app.delete(&format!("/api/v1/categories/{id}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = app.get(&format!("/api/v1/categories/{id}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn delete_rejects_a_category_still_used_by_todos_with_409(db: PgPool) {
    let app = TestApp::new(db.clone());
    let id = create_category(&app, "Education").await;

    sqlx::query!(
        "INSERT INTO todos (title, category_id) VALUES ($1, $2)",
        "Work with Rust",
        id
    )
    .execute(&db)
    .await
    .unwrap();

    let (status, body) = app.delete(&format!("/api/v1/categories/{id}")).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        body["error"],
        format!("category {id} is still used by todos")
    )
}
