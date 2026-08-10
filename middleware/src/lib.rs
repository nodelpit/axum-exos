use axum::{
    Extension, Json, Router,
    extract::Request,
    http::{HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};

pub fn app() -> Router {
    let protected = Router::new()
        .route("/api/data", get(get_data))
        .route("/api/whoami", get(get_whoami))
        .layer(middleware::from_fn(add_version_header))
        .layer(middleware::from_fn(require_auth));

    Router::new().route("/health", get(health)).merge(protected)
}

async fn get_data() -> &'static str {
    "data"
}

async fn get_whoami(Extension(key): Extension<AuthedKey>) -> String {
    key.0
}

async fn health() -> &'static str {
    "ok"
}

#[derive(Clone)]
struct AuthedKey(String);

async fn require_auth(mut request: Request, next: Next) -> Response {
    let Some(header) = request.headers().get("x-api-key") else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "missing api key"
            })),
        )
            .into_response();
    };

    match header.to_str() {
        Ok("secret") => {
            request
                .extensions_mut()
                .insert(AuthedKey("secret".to_string()));
            next.run(request).await
        }
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "invalid api key"
            })),
        )
            .into_response(),
    }
}

async fn add_version_header(request: Request, next: Next) -> Response {
    let mut res = next.run(request).await;

    res.headers_mut()
        .insert("x-api-version", HeaderValue::from_static("v1"));

    res
}
