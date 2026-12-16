use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::helpers::{
    TestApp, assert_error, assert_validation_error, create_category, timestamp, without_timestamps,
};

#[sqlx::test]
async fn create_returns_201_and_the_new_category(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app
        .post("/api/v1/categories", json!({"name": "Education"}))
        .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["name"], "Education");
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
    assert_error(&body, "CONFLICT", "category `Education` already exists");
}

#[sqlx::test]
async fn get_unknown_id_return_404(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app.get("/api/v1/categories/999999").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_error(&body, "NOT_FOUND", "category 999999 not found");
}

#[sqlx::test]
async fn list_returns_all_categories_ordered_by_id(db: PgPool) {
    let app = TestApp::new(db);
    create_category(&app, "Education").await;
    create_category(&app, "Work").await;

    let (status, body) = app.get("/api/v1/categories").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        without_timestamps(&body["data"]),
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
    assert_validation_error(
        &body,
        json!({"name": {"code": "length", "params": {"min": 1, "max": 50}}}),
    );
}

#[sqlx::test]
async fn create_reports_a_misspelled_name_as_required(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app
        .post("/api/v1/categories", json!({"nama": "Education"}))
        .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_validation_error(&body, json!({"name": {"code": "required", "params": {}}}));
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
    assert_eq!(body["data"]["name"], "Learning");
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
    assert_error(
        &body,
        "CONFLICT",
        &format!("category {id} is still used by todos"),
    );
}

#[sqlx::test]
async fn update_moves_updated_at_but_keeps_created_at(db: PgPool) {
    let app = TestApp::new(db);
    let (_, created) = app
        .post("/api/v1/categories", json!({"name": "Education"}))
        .await;
    let id = created["data"]["id"].as_i64().unwrap();

    let (status, updated) = app
        .patch(
            &format!("/api/v1/categories/{id}"),
            json!({"name": "Learning"}),
        )
        .await;

    let before = &created["data"];
    let after = &updated["data"];

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        timestamp(after, "created_at"),
        timestamp(before, "created_at")
    );
    assert!(timestamp(after, "updated_at") > timestamp(before, "updated_at"));
}
