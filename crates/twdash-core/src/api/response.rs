//! Reading responses: size limit, ETag, quota headers, 429 cooldown and error messages.

use reqwest::StatusCode;
use std::time::{Duration, Instant};

use super::COOLDOWN;
use crate::Error;

/// Bodies larger than this are refused.
const MAX_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone)]
pub struct Response {
    pub bytes: Vec<u8>,
    pub etag: Option<String>,
    pub not_modified: bool,
    pub quota_remaining: Option<String>,
}

pub(super) async fn decode(mut response: reqwest::Response) -> Result<Response, Error> {
    let status = response.status();
    let retry = response
        .headers()
        .get("Retry-After")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(60)
        .clamp(1, 86400);
    if status == StatusCode::TOO_MANY_REQUESTS {
        *COOLDOWN.lock().await = Some(Instant::now() + Duration::from_secs(retry));
    }
    let etag = response
        .headers()
        .get("ETag")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let quota_remaining = response
        .headers()
        .get("X-RateLimit-Remaining")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    if status == StatusCode::NOT_MODIFIED {
        return Ok(Response {
            bytes: vec![],
            etag,
            not_modified: true,
            quota_remaining,
        });
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_BYTES as u64)
    {
        return Err(Error::upstream(
            "回應超過 8 MiB，請縮小範圍或使用其他下載工具",
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| Error::network("資料連線中斷"))?
    {
        if bytes.len() + chunk.len() > MAX_BYTES {
            return Err(Error::upstream(
                "回應超過 8 MiB，請縮小範圍或使用其他下載工具",
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    if !status.is_success() {
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_default();
        let code = body
            .pointer("/error/code")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown_error");
        let message = match code {
            "quota_exceeded" => "今日請求額度已用完，臺灣時間午夜重設",
            "traffic_exceeded" => "今日流量已用完，臺灣時間午夜重設",
            "rate_limited" => "請求過於頻繁",
            "invalid_token" => "API 憑證無效，重新驗證後仍失敗",
            _ => "資料服務拒絕請求，請檢查查詢條件或稍後重試",
        };
        return Err(Error::Upstream(format!(
            "{message}（HTTP {}，{}）{}",
            status.as_u16(),
            code.chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                .take(60)
                .collect::<String>(),
            if status == StatusCode::TOO_MANY_REQUESTS {
                format!("；請於 {retry} 秒後重試")
            } else {
                String::new()
            }
        )));
    }
    Ok(Response {
        bytes,
        etag,
        not_modified: false,
        quota_remaining,
    })
}
