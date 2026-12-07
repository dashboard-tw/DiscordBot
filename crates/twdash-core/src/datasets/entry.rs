//! One cached answer, its revalidation data and its failure state.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use serde::de::DeserializeOwned;

use crate::Error;
use super::{client::DatasetResponse};

#[derive(Default)]
pub(super) struct Entry {
    pub(super) completed: Option<Instant>,
    pub(super) result: Option<Result<Arc<serde_json::Value>, Error>>,
    /// Last good body and its ETag, kept after expiry to revalidate with `If-None-Match`.
    pub(super) body: Option<Arc<serde_json::Value>>,
    pub(super) etag: Option<String>,
    /// When `body` was last confirmed current by upstream.
    pub(super) fetched: Option<Instant>,
    /// Consecutive failed fetches, and when the next fetch may be tried.
    pub(super) failures: u32,
    pub(super) retry_at: Option<Instant>,
}

impl Entry {
    /// The last good body, served while upstream is failing.
    pub(super) fn stale<T: DeserializeOwned>(&self) -> Option<Result<DatasetResponse<T>, Error>> {
        let body = self.body.as_ref()?;
        Some(serde_json::from_value((**body).clone()).map_err(Into::into).map(|body| DatasetResponse {
            body,
            cached: true,
            stale: true,
            age: self.fetched.map_or(Duration::ZERO, |t| t.elapsed()),
        }))
    }
}

/// What a fetch returned: a new body, or confirmation that the cached one is current.
pub(super) enum Fetched {
    Body(serde_json::Value, Option<String>),
    NotModified,
}
