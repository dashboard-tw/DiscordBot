//! The dashboard.tw REST API: URLs, requests and responses.

mod request;
mod response;
mod url;

pub use request::request;
pub use response::Response;
pub use url::url;

use response::decode;
use std::time::Instant;
use tokio::sync::Mutex;

/// Set after a `429 Too Many Requests`: no request is sent until this time.
static COOLDOWN: Mutex<Option<Instant>> = Mutex::const_new(None);

#[cfg(test)]
mod tests;
