use axum::{Router, routing::get};

pub fn app() -> Router {
    Router::new()
        .route("/", get(|| async { "Hello, Axum!" }))
        .route("/health", get(health))
        .route("/ping", get(ping).post(ping_post))
}

async fn health() -> &'static str {
    "OK"
}

async fn ping() -> &'static str {
    "pong"
}

async fn ping_post() -> &'static str {
    "pong(POST)"
}
