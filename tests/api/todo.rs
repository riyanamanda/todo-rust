use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::helpers::{
    TestApp, assert_error, assert_validation_error, create_category, timestamp, without_timestamps,
};

// create a todo through the API and return its id
async fn create_todo(app: &TestApp, title: &str, category_id: i64) -> i64 {
    let (_, body) = app
        .post(
            "/api/v1/todos",
            json!({"title": title, "category_id": category_id}),
        )
        .await;

    body["data"]["id"].as_i64().unwrap()
}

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
        without_timestamps(&body["data"]),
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
    assert_error(&body, "VALIDATION_ERROR", "category 999999 does not exist");
    assert_eq!(
        body["error"]["details"],
        json!({"category_id": {"code": "not_found", "params": {}}})
    );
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
    assert_validation_error(
        &body,
        json!({"title": {"code": "length", "params": {"min": 1, "max": 200}}}),
    );
}

#[sqlx::test]
async fn create_reports_a_missing_category_id_as_required(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app
        .post("/api/v1/todos", json!({"title": "Learn Rust"}))
        .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_validation_error(
        &body,
        json!({"category_id": {"code": "required", "params": {}}}),
    );
}

#[sqlx::test]
async fn create_reports_every_broken_field_at_once(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app
        .post("/api/v1/todos", json!({"titel": "Learn Rust"}))
        .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_validation_error(
        &body,
        json!({
            "category_id": {"code": "required", "params": {}},
            "title": {"code": "required", "params": {}}
        }),
    );
}

#[sqlx::test]
async fn list_returns_all_todos_ordered_by_id(db: PgPool) {
    let app = TestApp::new(db);
    let education = create_category(&app, "Education").await;
    let sport = create_category(&app, "Sport").await;
    let learn = create_todo(&app, "Learn Rust", education).await;
    let morning = create_todo(&app, "Morning Run", sport).await;

    let (status, body) = app.get("/api/v1/todos").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        without_timestamps(&body["data"]),
        json!([
            {
                "id": learn,
                "title": "Learn Rust",
                "completed": false,
                "category": {"id": education, "name": "Education"}
            },
            {
                "id": morning,
                "title": "Morning Run",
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
    let id = created["data"]["id"].as_i64().unwrap();

    let (status, body) = app.get(&format!("/api/v1/todos/{id}")).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, created);
}

#[sqlx::test]
async fn get_unknown_id_returns_404(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app.get("/api/v1/todos/999999").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_error(&body, "NOT_FOUND", "todo 999999 not found");
}

#[sqlx::test]
async fn get_with_a_non_numeric_id_returns_400(db: PgPool) {
    let app = TestApp::new(db);

    let (status, _) = app.get("/api/v1/todos/abc").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn update_changes_only_the_fields_sent(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let id = create_todo(&app, "Learn Rust", category_id).await;

    let (status, body) = app
        .patch(&format!("/api/v1/todos/{id}"), json!({"completed": true}))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        without_timestamps(&body["data"]),
        json!({
            "id": id,
            "title": "Learn Rust",
            "completed": true,
            "category": {"id": category_id, "name": "Education"}
        })
    );
}

#[sqlx::test]
async fn update_moves_the_todo_to_another_category(db: PgPool) {
    let app = TestApp::new(db);
    let education = create_category(&app, "Education").await;
    let sport = create_category(&app, "Sport").await;
    let id = create_todo(&app, "Learn Rust", education).await;

    let (status, body) = app
        .patch(
            &format!("/api/v1/todos/{id}"),
            json!({"category_id": sport}),
        )
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["data"]["category"],
        json!({"id": sport, "name": "Sport"})
    );
}

#[sqlx::test]
async fn update_rejects_an_unknown_category_with_400(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let id = create_todo(&app, "Learn Rust", category_id).await;

    let (status, body) = app
        .patch(
            &format!("/api/v1/todos/{id}"),
            json!({"category_id": 999999}),
        )
        .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_error(&body, "VALIDATION_ERROR", "category 999999 does not exist");
    assert_eq!(
        body["error"]["details"],
        json!({"category_id": {"code": "not_found", "params": {}}})
    );
}

#[sqlx::test]
async fn update_rejects_a_blank_title_with_400(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let id = create_todo(&app, "Learn Rust", category_id).await;

    let (status, body) = app
        .patch(&format!("/api/v1/todos/{id}"), json!({"title": "   "}))
        .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_validation_error(
        &body,
        json!({"title": {"code": "length", "params": {"min": 1, "max": 200}}}),
    );
}

#[sqlx::test]
async fn update_rejects_an_unknown_field_with_422(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let id = create_todo(&app, "Learn Rust", category_id).await;

    let (status, body) = app
        .patch(&format!("/api/v1/todos/{id}"), json!({"titel": "typo"}))
        .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "INVALID_BODY");
}

#[sqlx::test]
async fn update_unknown_id_returns_404(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app
        .patch("/api/v1/todos/999999", json!({"completed": true}))
        .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_error(&body, "NOT_FOUND", "todo 999999 not found");
}

#[sqlx::test]
async fn delete_returns_204_and_the_todo_is_gone(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let id = create_todo(&app, "Learn Rust", category_id).await;

    let (status, body) = app.delete(&format!("/api/v1/todos/{id}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, Value::Null);

    let (status, _) = app.get(&format!("/api/v1/todos/{id}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn delete_unknown_id_returns_404(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app.delete("/api/v1/todos/999999").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_error(&body, "NOT_FOUND", "todo 999999 not found");
}

#[sqlx::test]
async fn deleting_the_last_todo_frees_its_category(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let id = create_todo(&app, "Learn Rust", category_id).await;
    app.delete(&format!("/api/v1/todos/{id}")).await;

    let (status, _) = app
        .delete(&format!("/api/v1/categories/{category_id}"))
        .await;

    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn list_filters_by_category(db: PgPool) {
    let app = TestApp::new(db);
    let education = create_category(&app, "Education").await;
    let sport = create_category(&app, "Sport").await;
    let learn = create_todo(&app, "Learn Rust", education).await;
    create_todo(&app, "Morning Run", sport).await;

    let (status, body) = app
        .get(&format!("/api/v1/todos?category_id={education}"))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        without_timestamps(&body["data"]),
        json!([{
            "id": learn,
            "title": "Learn Rust",
            "completed": false,
            "category": {"id": education, "name": "Education"}
        }])
    );
}

#[sqlx::test]
async fn list_with_an_unused_category_returns_an_empty_array(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;

    let (status, body) = app
        .get(&format!("/api/v1/todos?category_id={category_id}"))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], json!([]));
}

#[sqlx::test]
async fn list_rejects_a_non_numeric_category_id_with_400(db: PgPool) {
    let app = TestApp::new(db);

    let (status, _) = app.get("/api/v1/todos?category_id=abc").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn list_filters_by_completed(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let done = create_todo(&app, "Learn Rust", category_id).await;
    create_todo(&app, "Learn Go", category_id).await;
    app.patch(&format!("/api/v1/todos/{done}"), json!({"completed": true}))
        .await;

    let (status, body) = app.get("/api/v1/todos?completed=true").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["id"], done);
}

#[sqlx::test]
async fn list_combines_both_filters(db: PgPool) {
    let app = TestApp::new(db);
    let education = create_category(&app, "Education").await;
    let sport = create_category(&app, "Sport").await;
    let learn = create_todo(&app, "Learn Rust", education).await;
    let read = create_todo(&app, "Read a book", education).await;
    create_todo(&app, "Morning Run", sport).await;
    app.patch(
        &format!("/api/v1/todos/{learn}"),
        json!({"completed": true}),
    )
    .await;

    let (status, body) = app
        .get(&format!(
            "/api/v1/todos?category_id={education}&completed=false"
        ))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["id"], read);
}

#[sqlx::test]
async fn list_paginates_with_page_and_per_page(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    create_todo(&app, "First", category_id).await;
    create_todo(&app, "Second", category_id).await;
    let third = create_todo(&app, "Third", category_id).await;

    let (status, body) = app.get("/api/v1/todos?page=2&per_page=2").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["id"], third);
    assert_eq!(
        body["meta"],
        json!({"page": 2, "per_page": 2, "total": 3, "total_pages": 2})
    );
}

#[sqlx::test]
async fn list_uses_20_per_page_by_default(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    for n in 1..=21 {
        create_todo(&app, &format!("Todo {n}"), category_id).await;
    }

    let (status, body) = app.get("/api/v1/todos").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 20);
    assert_eq!(
        body["meta"],
        json!({"page": 1, "per_page": 20, "total": 21, "total_pages": 2})
    );
}

#[sqlx::test]
async fn list_total_counts_only_the_filtered_todos(db: PgPool) {
    let app = TestApp::new(db);
    let education = create_category(&app, "Education").await;
    let sport = create_category(&app, "Sport").await;
    create_todo(&app, "Learn Rust", education).await;
    create_todo(&app, "Morning Run", sport).await;

    let (status, body) = app
        .get(&format!("/api/v1/todos?category_id={education}"))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["meta"]["total"], 1);
}

#[sqlx::test]
async fn list_page_beyond_the_end_returns_empty_data(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    create_todo(&app, "Learn Rust", category_id).await;

    let (status, body) = app.get("/api/v1/todos?page=5").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], json!([]));
    assert_eq!(body["meta"]["total"], 1);
}

#[sqlx::test]
async fn list_rejects_invalid_pagination_with_400(db: PgPool) {
    let app = TestApp::new(db);

    let (status, body) = app.get("/api/v1/todos?page=0").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_validation_error(
        &body,
        json!({"page": {"code": "range", "params": {"min": 1}}}),
    );

    let (status, body) = app.get("/api/v1/todos?per_page=101").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_validation_error(
        &body,
        json!({"per_page": {"code": "range", "params": {"min": 1, "max": 100}}}),
    );
}

#[sqlx::test]
async fn update_moves_updated_at_but_keeps_created_at(db: PgPool) {
    let app = TestApp::new(db);
    let category_id = create_category(&app, "Education").await;
    let (_, created) = app
        .post(
            "/api/v1/todos",
            json!({"title": "Learn Rust", "category_id": category_id}),
        )
        .await;
    let id = created["data"]["id"].as_i64().unwrap();

    let (status, updated) = app
        .patch(&format!("/api/v1/todos/{id}"), json!({"completed": true}))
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
