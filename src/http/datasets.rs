use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use crate::{
    bot::Error,
    models::common::{LatestResponse, SitesResponse},
};

pub const CACHE_TTL: Duration = Duration::from_secs(600);

#[derive(Clone, Debug, Default, Hash, PartialEq, Eq)]
pub struct Query {
    pub county: Option<String>,
    pub site: Option<String>,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Endpoint {
    Latest,
    Sites,
}

impl Endpoint {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Latest => "latest",
            Self::Sites => "sites",
        }
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Key {
    dataset: String,
    endpoint: Endpoint,
    query: Query,
}

#[derive(Default)]
struct Entry {
    completed: Option<Instant>,
    result: Option<Result<Arc<serde_json::Value>, String>>,
}

#[derive(Default)]
pub struct DatasetClient {
    entries: Mutex<HashMap<Key, Arc<Mutex<Entry>>>>,
}

#[derive(Clone, Default)]
pub struct SampleLanguages {
    c: Vec<String>,
    cpp: Vec<String>,
    csharp: Vec<String>,
    curl: String,
    go: Vec<String>,
    java: String,
    javascript: String,
    kotlin: String,
    mcp: Vec<String>,
    php: String,
    powershell: String,
    python: String,
    r: String,
    ruby: String,
    rust: Vec<String>,
    swift: String,
}

pub struct DatasetResponse<T> {
    pub body: T,
    pub cached: bool,
    pub age: Duration,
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
        super::api::url(dataset, endpoint, &query)?;
        let key = Key {
            dataset: dataset.to_owned(),
            endpoint,
            query,
        };
        self.request_with(key.clone(), || self.fetch(&key)).await
    }

    async fn request_with<T, F, Fut>(&self, key: Key, fetch: F) -> Result<DatasetResponse<T>, Error>
    where
        T: DeserializeOwned,
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<serde_json::Value, Error>>,
    {
        let entry = {
            let mut entries = self.entries.lock().await;
            if !entries.contains_key(&key) && entries.len() >= 512 {
                entries.retain(|_, entry| {
                    entry
                        .try_lock()
                        .map(|e| {
                            Arc::strong_count(entry) > 1
                                || (e.result.as_ref().is_some_and(Result::is_ok)
                                    && e.completed.is_some_and(|t| t.elapsed() < CACHE_TTL))
                        })
                        .unwrap_or(true)
                });
                if entries.len() >= 512 {
                    return Err("Dataset query cache is full".into());
                }
            }
            entries.entry(key.clone()).or_default().clone()
        };
        let mut entry = entry.lock().await;
        if let (Some(completed), Some(result)) = (entry.completed, &entry.result) {
            if completed.elapsed() < CACHE_TTL && result.is_ok() {
                return match result {
                    Ok(body) => Ok(DatasetResponse {
                        body: serde_json::from_value((**body).clone())?,
                        cached: true,
                        age: completed.elapsed(),
                    }),
                    Err(message) => Err(message.clone().into()),
                };
            }
        }
        let result = fetch().await.map(Arc::new).map_err(|e| e.to_string());
        entry.completed = Some(Instant::now());
        entry.result = Some(result.clone());
        match result {
            Ok(body) => Ok(DatasetResponse {
                body: serde_json::from_value((*body).clone())?,
                cached: false,
                age: Duration::ZERO,
            }),
            Err(message) => Err(message.into()),
        }
    }

    async fn fetch(&self, key: &Key) -> Result<serde_json::Value, Error> {
        let url = super::api::url(&key.dataset, key.endpoint, &key.query)?;
        let response = super::api::request(url).await?;
        let body: serde_json::Value = serde_json::from_slice(&response.bytes)
            .map_err(|_| "Invalid dataset response format")?;
        if !body.get("data").is_some_and(|data| data.is_array()) {
            return Err("Invalid dataset response format".into());
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn key(site: &str) -> Key {
        Key {
            dataset: "weather_obs".into(),
            endpoint: Endpoint::Latest,
            query: Query {
                county: Some("63000".into()),
                site: Some(site.into()),
            },
        }
    }

    #[tokio::test]
    async fn successful_queries_are_cached_and_filters_are_isolated() {
        let client = DatasetClient::default();
        let first: DatasetResponse<Value> = client
            .request_with(key("A"), || async { Ok(json!({"data": [{"temp_c": 25}]})) })
            .await
            .unwrap();
        assert!(!first.cached);
        let cached: DatasetResponse<Value> = client
            .request_with(key("A"), || async { panic!("cache hit must not fetch") })
            .await
            .unwrap();
        assert!(cached.cached);
        assert_eq!(first.body, cached.body);
        let other: DatasetResponse<Value> = client
            .request_with(key("B"), || async { Ok(json!({"data": []})) })
            .await
            .unwrap();
        assert!(!other.cached);
    }

    #[tokio::test]
    async fn expired_queries_refresh_and_failures_are_retried() {
        let client = DatasetClient::default();
        let failed = client
            .request_with::<Value, _, _>(key("A"), || async { Err("test failure".into()) })
            .await;
        assert!(failed.is_err());
        let recovered: DatasetResponse<Value> = client
            .request_with(key("A"), || async { Ok(json!({"data": [1]})) })
            .await
            .unwrap();
        assert!(!recovered.cached);
        let entry = client.entries.lock().await.get(&key("A")).unwrap().clone();
        entry.lock().await.completed = Some(Instant::now() - CACHE_TTL);
        let updated: DatasetResponse<Value> = client
            .request_with(key("A"), || async { Ok(json!({"data": [2]})) })
            .await
            .unwrap();
        assert!(!updated.cached);
        assert_eq!(updated.body["data"][0], 2);
    }

    #[tokio::test]
    async fn concurrent_identical_queries_fetch_once() {
        let client = DatasetClient::default();
        let first = client.request_with::<Value, _, _>(key("A"), || async {
            tokio::task::yield_now().await;
            Ok(json!({"data": []}))
        });
        let second =
            client.request_with::<Value, _, _>(key("A"), || async { panic!("duplicate fetch") });
        let (first, second) = tokio::join!(first, second);
        assert!(!first.unwrap().cached);
        assert!(second.unwrap().cached);
    }
}
