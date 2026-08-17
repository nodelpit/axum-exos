use std::sync::Arc;

#[derive(Clone)]
pub struct Config {
    pub name: Arc<str>,
    pub version: Arc<str>,
}

impl Config {
    pub fn new() -> Config {
        Config {
            name: Arc::from("axum-exos"),
            version: Arc::from("v1"),
        }
    }
}
