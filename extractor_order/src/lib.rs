use axum::extract::Path;
use axum::http::header::HeaderMap;
use axum::{
    Json, Router,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

pub fn app() -> Router {
    Router::new()
        .route("/echo/{id}", post(post_echo_id))
        .route("/echo-source/{id}", post(post_echo_source))
        .route("/whoami", get(get_whoami))
}

#[derive(Deserialize)]
struct Payload {
    value: String,
}

#[derive(Serialize)]
struct PostEchoResponse {
    id: u64,
    value: String,
}

#[derive(Serialize)]
struct PostEchoSourceResponse {
    id: u64,
    source: String,
    value: String,
}

#[axum::debug_handler]
async fn post_echo_id(Json(payload): Json<Payload>, Path(id): Path<u64>) -> Json<PostEchoResponse> {
    let v = PostEchoResponse {
        id,
        value: payload.value,
    };

    Json(v)
}

async fn post_echo_source(
    Path(id): Path<u64>,
    headers: HeaderMap,
    Json(payload): Json<Payload>,
) -> Json<PostEchoSourceResponse> {
    let h = headers
        .get("x-source")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let v = PostEchoSourceResponse {
        id,
        source: h.to_string(),
        value: payload.value,
    };

    Json(v)
}

async fn get_whoami(headers: HeaderMap) -> String {
    let h = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");
    h.to_string()
}
