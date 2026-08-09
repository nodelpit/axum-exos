use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router, routing::get};

pub fn app() -> Router {
    Router::new()
        .route("/public", get(get_public_api))
        .route("/private", get(get_private_api))
}

async fn get_public_api() -> &'static str {
    "public"
}

async fn get_private_api(_key: ApiKey) -> &'static str {
    "private ok"
}

struct ApiKey;

enum ApiKeyRejection {
    Missing,
    Invalid,
}

impl IntoResponse for ApiKeyRejection {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Invalid => (StatusCode::UNAUTHORIZED, "invalid api key"),

            Self::Missing => (StatusCode::UNAUTHORIZED, "missing api key"),
        };

        (status, Json(serde_json::json!({"error": message}))).into_response()
    }
}

impl<S> FromRequestParts<S> for ApiKey
where
    S: Send + Sync,
{
    type Rejection = ApiKeyRejection;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let Some(header) = parts.headers.get("x-api-key") else {
            return Err(ApiKeyRejection::Missing);
        };

        match header.to_str() {
            Ok("secret") => Ok(ApiKey),
            _ => Err(ApiKeyRejection::Invalid),
        }
    }
}
