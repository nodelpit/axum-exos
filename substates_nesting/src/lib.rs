mod config;
mod error;
mod store;
use axum::{
    Json, Router,
    extract::{FromRef, Path, State},
    http::StatusCode,
    routing::get,
};
use serde::Deserialize;

use crate::config::Config;
use crate::error::AppError;
use crate::store::Item;
use crate::store::ItemStore;

#[derive(Clone, FromRef)]
pub struct AppState {
    pub config: Config,
    pub store: ItemStore,
}

#[derive(Deserialize)]
struct CreateItem {
    name: String,
}

pub fn app() -> Router {
    let state = AppState {
        config: Config::new(),
        store: ItemStore::new(),
    };

    Router::new()
        .nest("/meta", meta_router())
        .nest("/items", items_router())
        .with_state(state)
}

fn meta_router() -> Router<AppState> {
    Router::new().route("/info", get(get_meta_info))
}

fn items_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_items).post(create_item))
        .route("/{id}", get(get_item))
}

async fn get_meta_info(State(config): State<Config>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": *config.name,
        "version": *config.version,
    }))
}

async fn get_item(
    State(store): State<ItemStore>,
    Path(id): Path<u64>,
) -> Result<Json<Item>, AppError> {
    store.get(id).ok_or(AppError::NotFound).map(Json)
}

async fn create_item(
    State(store): State<ItemStore>,
    Json(payload): Json<CreateItem>,
) -> Result<(StatusCode, Json<Item>), AppError> {
    let name = store.create(payload.name);

    Ok(((StatusCode::CREATED), Json(name)))
}

async fn list_items(State(store): State<ItemStore>) -> Json<Vec<Item>> {
    let all = store.all();

    Json(all)
}
