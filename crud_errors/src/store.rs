use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use serde::Serialize;

#[derive(Clone)]
pub struct AppState {
    pub items: Arc<RwLock<HashMap<u64, Item>>>,
    pub next_id: Arc<RwLock<u64>>,
}

#[derive(Serialize, Clone)]
pub struct Item {
    pub name: String,
    pub id: u64,
}

impl AppState {
    pub fn create(&self, name: String) -> Item {
        let mut next_id = self.next_id.write().unwrap();
        let mut items = self.items.write().unwrap();

        let item = Item { name, id: *next_id };

        *next_id += 1;

        items.insert(item.id, item.clone());

        item
    }

    pub fn all(&self) -> Vec<Item> {
        let items = self.items.read().unwrap();

        let mut value: Vec<_> = items.values().cloned().collect();

        value.sort_by_key(|item| item.id);

        value
    }

    pub fn get(&self, id: u64) -> Option<Item> {
        let items = self.items.read().unwrap();

        items.get(&id).cloned()
    }

    pub fn update(&self, id: u64, name: String) -> Option<Item> {
        let mut items = self.items.write().unwrap();

        match items.get_mut(&id) {
            Some(item) => {
                item.name = name;
                Some(item.clone())
            }
            None => None,
        }
    }

    pub fn delete(&self, id: u64) -> bool {
        let mut items = self.items.write().unwrap();

        items.remove(&id).is_some()
    }
}
