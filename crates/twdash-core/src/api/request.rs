//! Authenticated GET requests with one retry on a rejected token.

use reqwest::{StatusCode, Url};
use std::time::{Duration, Instant};

use super::{COOLDOWN, Response, decode};
use crate::{Error, auth::token, http::HttpClient};

/// Sends a GET; with `etag`, upstream may answer `304 Not Modified` instead of the body.
pub async fn request(url: Url, etag: Option<&str>) -> Result<Response, Error> {
    if let Some(until) = *COOLDOWN.lock().await {
        if let Some(wait) = until.checked_duration_since(Instant::now()) {
            return Err(Error::Cooldown(wait.as_secs() + 1));
        }
    }
    let mut bearer = token::access_token().await?;
    for attempt in 0..2 {
        let mut builder = HttpClient::get()
            .client
            .get(url.clone())
            .timeout(Duration::from_secs(10));
        builder = builder.bearer_auth(&bearer);
        if let Some(etag) = etag {
            builder = builder.header(reqwest::header::IF_NONE_MATCH, etag);
        }
        let response = builder
            .send()
            .await
            .map_err(|_| Error::network("無法連線至資料服務"))?;
        if response.status() == StatusCode::UNAUTHORIZED && attempt == 0 {
            bearer = token::renew_rejected(&bearer).await?;
            continue;
        }
        return decode(response).await;
    }
    Err(Error::auth("API 驗證失敗"))
}
