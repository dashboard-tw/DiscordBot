//! What can go wrong when talking to dashboard.tw.
//!
//! Every message is written for the person who ran the command; nothing in them comes from
//! a URL or a token. Errors are `Clone` so a cached failure can be answered again.

/// An error from the data layer.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The query is not allowed for this dataset; nothing was sent.
    #[error("{0}")]
    Invalid(String),
    /// The service could not be reached, or the connection broke.
    #[error("{0}")]
    Network(String),
    /// The service refused the request or sent something unusable.
    #[error("{0}")]
    Upstream(String),
    /// Requests are paused after `429 Too Many Requests`.
    #[error("API 暫停請求，請於 {0} 秒後重試")]
    Cooldown(u64),
    /// Getting or renewing the access token failed.
    #[error("{0}")]
    Auth(String),
    /// A local failure: a full cache, unreadable data, a bad address.
    #[error("{0}")]
    Internal(String),
}

impl Error {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }

    pub fn network(message: impl Into<String>) -> Self {
        Self::Network(message.into())
    }

    pub fn upstream(message: impl Into<String>) -> Self {
        Self::Upstream(message.into())
    }

    pub fn auth(message: impl Into<String>) -> Self {
        Self::Auth(message.into())
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Network(error.without_url().to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Internal(format!("Unreadable data: {error}"))
    }
}
