use axum::Json;
use axum::http::StatusCode;
use axum::{Router, routing::post};
use serde::{Deserialize, Serialize};

pub fn app() -> Router {
    Router::new()
        .route("/echo", post(echo_roundtrip))
        .route("/sum", post(sum_of_numbers))
        .route("/users", post(users_id))
}

#[derive(Deserialize, Serialize)]
struct Msg {
    content: String,
}

#[derive(Deserialize)]
struct Numbers {
    values: Vec<i64>,
}

#[derive(Serialize)]
struct SumResult {
    sum: i64,
    count: usize,
}

#[derive(Deserialize)]
struct NewUser {
    name: String,
    email: String,
}

#[derive(Serialize)]
struct CreatedUser {
    name: String,
    email: String,
    id: u64,
}

async fn echo_roundtrip(Json(payload): Json<Msg>) -> Json<Msg> {
    Json(payload)
}

async fn sum_of_numbers(Json(payload): Json<Numbers>) -> Json<SumResult> {
    let sum = payload.values.iter().sum();
    let count = payload.values.len();

    Json(SumResult { sum, count })
}

async fn users_id(
    Json(payload): Json<NewUser>,
) -> Result<(StatusCode, Json<CreatedUser>), StatusCode> {
    Ok((
        StatusCode::CREATED,
        Json(CreatedUser {
            name: payload.name,
            email: payload.email,
            id: 1,
        }),
    ))
}
