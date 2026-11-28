use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::Value;
use tower::ServiceExt;

async fn request(app: &Router, method: &str, uri: &str, body: &str) -> (StatusCode, Vec<u8>) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    (status, body.to_vec())
}

#[tokio::test]
#[ignore = "requires the local PostgreSQL database from compose.yaml"]
async fn tasks_round_trip() {
    dotenvy::dotenv().ok();
    let dsn = std::env::var("DATABASE_URL").expect("set DATABASE_URL or copy .env.example to .env");
    let db = tasks_api::connect(&dsn).await.unwrap();
    tasks_api::migrate(&db).await.unwrap();
    let app = tasks_api::app(db);

    let (status, _) = request(&app, "GET", "/health", "").await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = request(&app, "POST", "/tasks", "{").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = request(&app, "POST", "/tasks", r#"{"title":"  "}"#).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = request(&app, "POST", "/tasks", r#"{"title":"x\u0000y"}"#).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = request(&app, "GET", "/tasks?offset=18446744073709551615", "").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, body) = request(&app, "POST", "/tasks", r#"{"title":"  Изучить Rust  "}"#).await;
    assert_eq!(status, StatusCode::CREATED);
    let task: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(task["title"], "Изучить Rust");
    assert_eq!(task["done"], false);
    let path = format!("/tasks/{}", task["id"].as_i64().unwrap());

    let (status, body) = request(&app, "GET", &path, "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), task);

    let (status, body) = request(&app, "PATCH", &path, r#"{"done":true}"#).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["done"],
        true
    );
    let (status, _) = request(&app, "PATCH", &path, r#"{"done":true}"#).await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = request(&app, "GET", "/tasks?done=true&limit=1", "").await;
    assert_eq!(status, StatusCode::OK);
    let tasks: Vec<Value> = serde_json::from_slice(&body).unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["done"], true);

    let (status, body) = request(&app, "DELETE", &path, "").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());
    for (method, body) in [("GET", ""), ("PATCH", r#"{"done":false}"#), ("DELETE", "")] {
        let (status, _) = request(&app, method, &path, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
