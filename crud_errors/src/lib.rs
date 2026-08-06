mod error;
mod store;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::error::AppError;
use crate::store::AppState;
use crate::store::Item;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};

use axum::extract::Path;

#[derive(Deserialize)]
struct CreateItem {
    name: String,
}

pub fn app() -> Router {
    let state = AppState {
        items: Arc::new(RwLock::new(HashMap::new())),
        next_id: Arc::new(RwLock::new(1)),
    };

    Router::new()
        .route("/items", post(create_item).get(list_items))
        .route(
            "/items/{id}",
            get(get_item).put(update_item).delete(delete_item),
        )
        .with_state(state)
}

async fn create_item(
    State(state): State<AppState>,
    Json(payload): Json<CreateItem>,
) -> Result<(StatusCode, Json<Item>), AppError> {
    if payload.name.trim().is_empty() {
        return Err(AppError::Validation(
            "Le nom ne doit pas etre vide !".into(),
        ));
    }

    let item = state.create(payload.name);

    Ok(((StatusCode::CREATED), Json(item)))
}

async fn list_items(State(state): State<AppState>) -> Json<Vec<Item>> {
    let items = state.all();

    Json(items)
}

async fn get_item(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Item>, AppError> {
    state.get(id).ok_or(AppError::NotFound).map(Json)
}

async fn update_item(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<CreateItem>,
) -> Result<Json<Item>, AppError> {
    if payload.name.trim().is_empty() {
        return Err(AppError::Validation(
            "Le nom ne doit pas etre vide !".into(),
        ));
    }

    state
        .update(id, payload.name)
        .ok_or(AppError::NotFound)
        .map(Json)
}

async fn delete_item(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, AppError> {
    if state.delete(id) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound)
    }
}
