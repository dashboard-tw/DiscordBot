//! The current access token, shared by every request.

use std::sync::{Arc, OnceLock};
use std::time::Instant;
use tokio::sync::RwLock;

#[derive(Clone, Debug, serde::Deserialize)]
pub struct TokenAnswer {
    pub access_token: String,
    pub expires_in: u64,
}

#[derive(Default)]
pub struct TokenStore {
    pub token: Option<TokenAnswer>,
    pub token_updated_at: Option<Instant>,
}

pub type SharedStore = Arc<RwLock<TokenStore>>;

static STORE: OnceLock<SharedStore> = OnceLock::new();

pub fn init() {
    get();
}

pub fn get() -> SharedStore {
    STORE.get_or_init(SharedStore::default).clone()
}

pub async fn update_token(token: &str, expires_in: u64) {
    let store = get();
    let mut data = store.write().await;
    data.token = Some(TokenAnswer {
        access_token: token.to_owned(),
        expires_in,
    });
    data.token_updated_at = Some(Instant::now());
}
