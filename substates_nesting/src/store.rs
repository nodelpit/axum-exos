use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

pub struct Store {
    items: BTreeMap<u64, Item>,
    next_id: u64,
}

impl Store {
    fn new() -> Store {
        Store {
            items: BTreeMap::new(),
            next_id: 1,
        }
    }
}

#[derive(Clone)]
pub struct ItemStore {
    inner: Arc<RwLock<Store>>,
}

impl ItemStore {
    pub fn new() -> ItemStore {
        ItemStore {
            inner: Arc::new(RwLock::new(Store::new())),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Item {
    pub name: String,
    pub id: u64,
}

impl ItemStore {
    pub fn create(&self, name: String) -> Item {
        let mut store = self.inner.write().unwrap();

        let next_id = store.next_id;

        let item = Item { name, id: next_id };

        store.next_id += 1;

        store.items.insert(item.id, item.clone());

        item
    }

    pub fn all(&self) -> Vec<Item> {
        let store = self.inner.read().unwrap();

        let value: Vec<_> = store.items.values().cloned().collect();

        value
    }

    pub fn get(&self, id: u64) -> Option<Item> {
        let store = self.inner.read().unwrap();

        store.items.get(&id).cloned()
    }
}
