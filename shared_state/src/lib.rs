use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{
    Router,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
struct AppState {
    store: Arc<RwLock<Store>>,
}

struct Store {
    items: BTreeMap<u64, Item>,
    next_id: u64,
}

#[derive(Serialize, Clone)]
struct Item {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct NewItem {
    name: String,
}

pub fn app() -> Router {
    let state = AppState {
        store: Arc::new(RwLock::new(Store {
            items: BTreeMap::new(),
            next_id: 1,
        })),
    };

    Router::new()
        .route("/items", post(create_item).get(get_items))
        .route("/items/{id}", get(get_item))
        .route("/count", get(count_items))
        .with_state(state)
}

async fn create_item(
    State(state): State<AppState>,
    Json(payload): Json<NewItem>,
) -> (StatusCode, Json<Item>) {
    let mut store = state.store.write().unwrap();

    let item = Item {
        id: store.next_id,
        name: payload.name,
    };

    store.items.insert(item.id.clone(), item.clone());
    store.next_id += 1;
    (StatusCode::CREATED, Json(item))
}

async fn get_items(State(state): State<AppState>) -> Json<Vec<Item>> {
    let store = state.store.read().unwrap();

    let items: Vec<Item> = store.items.values().cloned().collect();

    Json(items)
}

async fn get_item(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Item>, StatusCode> {
    let store = state.store.read().unwrap();

    match store.items.get(&id) {
        Some(item) => Ok(Json(item.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn count_items(State(state): State<AppState>) -> String {
    let store = state.store.read().unwrap();

    let count = store.items.len();

    count.to_string()
}
