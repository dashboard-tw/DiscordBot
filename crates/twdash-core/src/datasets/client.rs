//! The shared dataset client: caching, request coalescing, ETag revalidation and backoff.

use std::{
    collections::HashMap,
    sync::Arc,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use super::{
    backoff::{backoff, jitter},
    entry::{Entry, Fetched, decode},
    query::{Endpoint, Key, Query},
};
use crate::{
    Error,
    models::common::{LatestResponse, SitesResponse},
};

/// A new body version; never 0, so 0 can mean "no body".
fn next_version() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Most distinct queries kept at once.
pub(super) const MAX_ENTRIES: usize = 512;

#[derive(Default)]
pub struct DatasetClient {
    pub(super) entries: Mutex<HashMap<Key, Arc<Mutex<Entry>>>>,
}

pub struct DatasetResponse<T> {
    pub body: T,
    pub cached: bool,
    /// Upstream is failing and this is the last copy it served.
    pub stale: bool,
    pub age: Duration,
    /// Names this body: it changes only when upstream sends new data, so results derived from
    /// the body (such as charts) can be cached under it.
    pub version: u64,
}

impl DatasetClient {
    pub async fn latest<T: DeserializeOwned>(
        &self,
        dataset: &str,
        query: Query,
    ) -> Result<DatasetResponse<LatestResponse<T>>, Error> {
        self.request(dataset, Endpoint::Latest, query).await
    }

    pub async fn sites<T: DeserializeOwned>(
        &self,
        dataset: &str,
        query: Query,
    ) -> Result<DatasetResponse<SitesResponse<T>>, Error> {
        self.request(dataset, Endpoint::Sites, query).await
    }

    pub async fn request<T: DeserializeOwned>(
        &self,
        dataset: &str,
        endpoint: Endpoint,
        query: Query,
    ) -> Result<DatasetResponse<T>, Error> {
        crate::api::url(dataset, endpoint, &query)?;
        let key = Key {
            dataset: dataset.to_owned(),
            endpoint,
            query,
        };
        let fetch_key = key.clone();
        self.request_with(
            key,
            |etag| async move { Self::fetch(&fetch_key, etag).await },
        )
        .await
    }

    pub(super) async fn request_with<T, F, Fut>(
        &self,
        key: Key,
        fetch: F,
    ) -> Result<DatasetResponse<T>, Error>
    where
        T: DeserializeOwned,
        F: FnOnce(Option<String>) -> Fut,
        Fut: std::future::Future<Output = Result<Fetched, Error>>,
    {
        let ttl = key.ttl();
        let entry = {
            let mut entries = self.entries.lock().await;
            if !entries.contains_key(&key) && entries.len() >= MAX_ENTRIES {
                evict(&mut entries);
            }
            if entries.contains_key(&key) || entries.len() < MAX_ENTRIES {
                entries.entry(key.clone()).or_default().clone()
            } else {
                // Every cached query is in use right now: answer this one without keeping it.
                Arc::default()
            }
        };
        let mut entry = entry.lock().await;
        if let (Some(completed), Some(Ok(body))) = (entry.completed, &entry.result)
            && completed.elapsed() < ttl
        {
            return Ok(DatasetResponse {
                body: decode(body)?,
                cached: true,
                stale: false,
                age: completed.elapsed(),
                version: entry.version,
            });
        }
        // Upstream failed recently: wait out the backoff instead of asking again.
        if entry.retry_at.is_some_and(|t| t > Instant::now()) {
            if let Some(stale) = entry.stale() {
                return stale;
            }
            if let Some(Err(error)) = &entry.result {
                return Err(error.clone());
            }
        }
        // Expired: ask upstream whether the copy we hold is still current.
        let etag = entry.body.as_ref().and(entry.etag.clone());
        let result = match fetch(etag).await {
            Ok(Fetched::Body(body, etag)) => {
                let body = Arc::new(body);
                entry.body = Some(body.clone());
                entry.etag = etag;
                entry.version = next_version();
                Ok(body)
            }
            Ok(Fetched::NotModified) => entry.body.clone().ok_or_else(|| {
                Error::upstream("Dataset service answered 304 without a cached copy")
            }),
            Err(error) => Err(error),
        };
        let now = Instant::now();
        entry.completed = Some(now);
        entry.result = Some(result.clone());
        match result {
            Ok(body) => {
                entry.fetched = Some(now);
                entry.failures = 0;
                entry.retry_at = None;
                Ok(DatasetResponse {
                    body: decode(&body)?,
                    cached: false,
                    stale: false,
                    age: Duration::ZERO,
                    version: entry.version,
                })
            }
            Err(error) => {
                entry.failures += 1;
                entry.retry_at =
                    Some(now + jitter(backoff(entry.failures), (&key, entry.failures)));
                tracing::warn!(dataset = %key.dataset, failures = entry.failures, "dataset fetch failed: {error}");
                entry.stale().unwrap_or(Err(error))
            }
        }
    }

    pub(super) async fn fetch(key: &Key, etag: Option<String>) -> Result<Fetched, Error> {
        let url = crate::api::url(&key.dataset, key.endpoint, &key.query)?;
        let response = crate::api::request(url, etag.as_deref()).await?;
        if response.not_modified {
            return Ok(Fetched::NotModified);
        }
        let body: serde_json::Value = serde_json::from_slice(&response.bytes)
            .map_err(|_| Error::upstream("Invalid dataset response format"))?;
        if !body.get("data").is_some_and(|data| data.is_array()) {
            return Err(Error::upstream("Invalid dataset response format"));
        }
        Ok(Fetched::Body(body, response.etag))
    }
}

/// Makes room for a new query: drops expired entries, then the least recently answered ones.
/// Entries a request is using right now are never dropped.
fn evict(entries: &mut HashMap<Key, Arc<Mutex<Entry>>>) {
    let idle = |entry: &Arc<Mutex<Entry>>| Arc::strong_count(entry) == 1;
    entries.retain(|key, entry| {
        !idle(entry) || entry.try_lock().map_or(true, |e| e.is_live(key.ttl()))
    });
    if entries.len() < MAX_ENTRIES {
        return;
    }
    let mut oldest: Vec<(Option<Instant>, Key)> = entries
        .iter()
        .filter(|(_, entry)| idle(entry))
        .filter_map(|(key, entry)| entry.try_lock().ok().map(|e| (e.completed, key.clone())))
        .collect();
    oldest.sort_by_key(|(completed, _)| *completed);
    // An eighth at a time, so a full cache is not swept on every new query.
    for (_, key) in oldest.into_iter().take(MAX_ENTRIES / 8) {
        entries.remove(&key);
    }
}
