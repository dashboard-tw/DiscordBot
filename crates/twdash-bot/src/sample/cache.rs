//! Sample code and language lists fetched from GitHub, kept for the life of the process.

use std::collections::HashMap;
use std::sync::OnceLock;
use tokio::sync::RwLock;

static CACHE: OnceLock<RwLock<HashMap<String, String>>> = OnceLock::new();

fn cache() -> &'static RwLock<HashMap<String, String>> {
    CACHE.get_or_init(RwLock::default)
}

pub async fn get(key: &str) -> Option<String> {
    cache().read().await.get(key).cloned()
}

pub async fn set(key: &str, value: String) {
    cache().write().await.insert(key.to_owned(), value);
}
