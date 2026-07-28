use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::{Router, routing::get};
use serde::Deserialize;

pub fn app() -> Router {
    Router::new()
        .route("/hello/{name}", get(hello_name))
        .route("/add/{a}/{b}", get(add))
        .route("/search", get(search))
        .route("/users/{id}", get(get_users_id))
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    limit: Option<u32>,
}

async fn hello_name(Path(name): Path<String>) -> String {
    format!("Hello, {name}!")
}

async fn add(Path((a, b)): Path<(i64, i64)>) -> String {
    (a + b).to_string()
}

async fn search(Query(params): Query<SearchParams>) -> String {
    let limit = params.limit.unwrap_or(10);
    format!("{} - {}", params.q, limit)
}

async fn get_users_id(Path(user_id): Path<u32>) -> (StatusCode, String) {
    match user_id {
        1 => (StatusCode::OK, "Alice".to_string()),
        2 => (StatusCode::OK, "Bob".to_string()),
        _ => (StatusCode::NOT_FOUND, "...".to_string()),
    }
}
