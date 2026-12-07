//! What is asked for: dataset, endpoint and filters.

use std::time::Duration;

use super::{ttl::cache_ttl};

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
pub(super) struct Key {
    pub(super) dataset: String,
    pub(super) endpoint: Endpoint,
    pub(super) query: Query,
}

impl Key {
    pub(super) fn ttl(&self) -> Duration {
        cache_ttl(&self.dataset, self.endpoint)
    }
}
