use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::helpers::{TestApp, create_category};

#[sqlx::test]
async fn create_returns_201_with_the_category_nested(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;

    let (status, body) = app
        .post(
            "/api/v1/todos",
            json!({"title": "  Learn Rust  ", "category_id": category_id}),
        )
        .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        body,
        json!({
            "id": 1,
            "title": "Learn Rust",
            "completed": false,
            "category": {"id": category_id, "name": "Education"}
        })
    );
}

#[sqlx::test]
async fn create_rejects_an_unknown_category_with_400(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app
        .post(
            "/api/v1/todos",
            json!({"title": "Learn Rust", "category_id": 999999}),
        )
        .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "category 999999 does not exist");
}

#[sqlx::test]
async fn create_rejects_a_blank_title_with_400(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;

    let (status, body) = app
        .post(
            "/api/v1/todos",
            json!({"title": "   ", "category_id": category_id}),
        )
        .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "title: must be 1-200 characters");
}

#[sqlx::test]
async fn create_rejects_a_missing_category_id_with_422(db: PgPool) {
    let app = TestApp::new(db);

    let (status, _) = app
        .post("/api/v1/todos", json!({"title": "Learn Rust"}))
        .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn list_returns_all_todos_ordered_by_id(db: PgPool) {
    let app = TestApp::new(db);
    let education = create_category(&app, "Education").await;
    let sport = create_category(&app, "Sport").await;
    app.post(
        "/api/v1/todos",
        json!({"title": "Learn Rust", "category_id": education}),
    )
    .await;
    app.post(
        "/api/v1/todos",
        json!({"title": "Morning run", "category_id": sport}),
    )
    .await;

    let (status, body) = app.get("/api/v1/todos").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!([
            {
                "id": 1,
                "title": "Learn Rust",
                "completed": false,
                "category": {"id": education, "name": "Education"}
            },
            {
                "id": 2,
                "title": "Morning run",
                "completed": false,
                "category": {"id": sport, "name": "Sport"}
            }
        ])
    );
}

#[sqlx::test]
async fn get_returns_the_todo_with_its_category(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let (_, created) = app
        .post(
            "/api/v1/todos",
            json!({"title": "Learn Rust", "category_id": category_id}),
        )
        .await;
    let id = created["id"].as_i64().unwrap();

    let (status, body) = app.get(&format!("/api/v1/todos/{id}")).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, created);
}

#[sqlx::test]
async fn get_unknown_id_returns_404(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app.get("/api/v1/todos/999999").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "todo 999999 not found");
}

#[sqlx::test]
async fn get_with_a_non_numeric_id_returns_400(db: PgPool) {
    let app = TestApp::new(db);

    let (status, _) = app.get("/api/v1/todos/abc").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}
