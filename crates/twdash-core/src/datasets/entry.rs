//! One cached answer, its revalidation data and its failure state.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use serde::de::DeserializeOwned;

use super::client::DatasetResponse;
use crate::Error;

#[derive(Default)]
pub(super) struct Entry {
    pub(super) completed: Option<Instant>,
    pub(super) result: Option<Result<Arc<serde_json::Value>, Error>>,
    /// Last good body and its ETag, kept after expiry to revalidate with `If-None-Match`.
    pub(super) body: Option<Arc<serde_json::Value>>,
    pub(super) etag: Option<String>,
    /// Version of `body`, see `DatasetResponse::version`.
    pub(super) version: u64,
    /// When `body` was last confirmed current by upstream.
    pub(super) fetched: Option<Instant>,
    /// Consecutive failed fetches, and when the next fetch may be tried.
    pub(super) failures: u32,
    pub(super) retry_at: Option<Instant>,
}

impl Entry {
    /// Still worth keeping: a good answer within its lifetime, or a failure still backing off.
    pub(super) fn is_live(&self, ttl: Duration) -> bool {
        (self.result.as_ref().is_some_and(Result::is_ok)
            && self.completed.is_some_and(|t| t.elapsed() < ttl))
            || self.retry_at.is_some_and(|t| t > Instant::now())
    }

    /// The last good body, served while upstream is failing.
    pub(super) fn stale<T: DeserializeOwned>(&self) -> Option<Result<DatasetResponse<T>, Error>> {
        let body = self.body.as_ref()?;
        Some(decode(body).map(|body| DatasetResponse {
            body,
            cached: true,
            stale: true,
            age: self.fetched.map_or(Duration::ZERO, |t| t.elapsed()),
            version: self.version,
        }))
    }
}

/// Reads a cached body as `T` without copying it first.
pub(super) fn decode<T: DeserializeOwned>(body: &serde_json::Value) -> Result<T, Error> {
    Ok(T::deserialize(body)?)
}

/// What a fetch returned: a new body, or confirmation that the cached one is current.
pub(super) enum Fetched {
    Body(serde_json::Value, Option<String>),
    NotModified,
}
