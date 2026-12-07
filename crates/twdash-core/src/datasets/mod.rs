//! Dataset queries with a per-query cache.
//!
//! Answers stay fresh for a share of each dataset's update interval, are revalidated with
//! `If-None-Match` once stale, and while upstream fails the last good copy is served and
//! further requests wait out an exponential backoff.

mod backoff;
mod client;
mod entry;
mod query;
mod ttl;

pub use client::{DatasetClient, DatasetResponse};
pub use query::{Endpoint, Query};
pub use ttl::{DEFAULT_TTL, cache_ttl};

#[cfg(test)]
mod tests;
