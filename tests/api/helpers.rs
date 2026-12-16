use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode},
};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestApp {
    router: Router,
}

impl TestApp {
    pub fn new(db: PgPool) -> Self {
        Self {
            router: todo_app::app::build(db),
        }
    }

    pub async fn get(&self, uri: &str) -> (StatusCode, Value) {
        self.send(Method::GET, uri, None).await
    }

    pub async fn post(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.send(Method::POST, uri, Some(body)).await
    }

    pub async fn patch(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.send(Method::PATCH, uri, Some(body)).await
    }

    pub async fn delete(&self, uri: &str) -> (StatusCode, Value) {
        self.send(Method::DELETE, uri, None).await
    }

    async fn send(&self, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let request = Request::builder().method(method).uri(uri);

        let request = match body {
            Some(json) => request
                .header("content-type", "application/json")
                .body(Body::from(json.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap();

        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };

        (status, json)
    }
}

// create a category through the API and return its id
pub async fn create_category(app: &TestApp, name: &str) -> i64 {
    let (_, body) = app.post("/api/v1/categories", json!({"name": name})).await;

    body["data"]["id"].as_i64().unwrap()
}

// copy of a value without created_at and updated_at, which change on every run,
// so the rest of a response can still be compared with json!
pub fn without_timestamps(value: &Value) -> Value {
    let mut value = value.clone();
    remove_timestamps(&mut value);
    value
}

fn remove_timestamps(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("created_at");
            map.remove("updated_at");
        }
        Value::Array(items) => {
            for item in items {
                remove_timestamps(item);
            }
        }
        _ => {}
    }
}

// read a timestamp field such as created_at as a real time value
pub fn timestamp(value: &Value, field: &str) -> DateTime<Utc> {
    value[field].as_str().unwrap().parse().unwrap()
}

// check that an error body has this code and message
#[track_caller]
pub fn assert_error(body: &Value, code: &str, message: &str) {
    assert_eq!(body["error"]["code"], code);
    assert_eq!(body["error"]["message"], message);
}

// check that a validation error lists exactly these field errors
#[track_caller]
pub fn assert_validation_error(body: &Value, details: Value) {
    assert_error(body, "VALIDATION_ERROR", "validation failed");
    assert_eq!(body["error"]["details"], details);
}
