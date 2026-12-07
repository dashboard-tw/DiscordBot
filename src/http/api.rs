use crate::{bot::Error, config::BASE_URL, http::HttpClient, token};
use reqwest::{StatusCode, Url};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

const MAX_BYTES: usize = 8 * 1024 * 1024;
static COOLDOWN: Mutex<Option<Instant>> = Mutex::const_new(None);

pub(super) fn url(
    dataset: &str,
    endpoint: super::datasets::Endpoint,
    query: &super::datasets::Query,
) -> Result<Url, Error> {
    let station_only = crate::models::stations::DATASETS
        .iter()
        .any(|(id, _, _)| *id == dataset)
        && !crate::models::DATASETS.iter().any(|(id, _, _)| *id == dataset);
    if station_only && endpoint != super::datasets::Endpoint::Sites {
        return Err("此資料集目前僅提供測站清單查詢".into());
    }
    let (_, has_county, has_sites) = crate::models::DATASETS
        .iter()
        .chain(crate::models::stations::DATASETS.iter())
        .find(|(id, _, _)| *id == dataset)
        .ok_or("不支援的資料集")?;
    if endpoint == super::datasets::Endpoint::Sites && !has_sites {
        return Err("此資料集不提供測站清單".into());
    }
    let mut url = Url::parse(&format!(
        "{}/datasets/{}/{}",
        BASE_URL.trim_end_matches('/'),
        dataset,
        endpoint.as_str()
    ))?;
    if let Some(county) = &query.county {
        if !has_county || county.len() != 5 || !county.bytes().all(|b| b.is_ascii_digit()) {
            return Err("此資料集不支援縣市篩選，或縣市代碼不是五位數字".into());
        }
        url.query_pairs_mut().append_pair("county", county);
    }
    if let Some(site) = &query.site {
        if !has_sites || endpoint == super::datasets::Endpoint::Sites {
            return Err("此查詢不支援測站篩選".into());
        }
        if site.is_empty()
            || site.len() > 40
            || !site.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err("測站代碼須為 1–40 個英數字或連字號".into());
        }
        url.query_pairs_mut().append_pair("site", site);
    }
    Ok(url)
}

#[derive(Clone)]
pub struct Response {
    pub bytes: Vec<u8>,
    pub etag: Option<String>,
    pub not_modified: bool,
    pub quota_remaining: Option<String>,
}

pub(super) async fn request(url: Url) -> Result<Response, Error> {
    if let Some(until) = *COOLDOWN.lock().await {
        if let Some(wait) = until.checked_duration_since(Instant::now()) {
            return Err(format!("API 暫停請求，請於 {} 秒後重試", wait.as_secs() + 1).into());
        }
    }
    let mut bearer = token::access_token().await?;
    for attempt in 0..2 {
        let mut builder = HttpClient::get()
            .client
            .get(url.clone())
            .timeout(Duration::from_secs(10));
        builder = builder.bearer_auth(&bearer);
        let response = builder.send().await.map_err(|_| "無法連線至資料服務")?;
        if response.status() == StatusCode::UNAUTHORIZED && attempt == 0 {
            bearer = token::renew_rejected(&bearer).await?;
            continue;
        }
        return decode(response).await;
    }
    Err("API 驗證失敗".into())
}

async fn decode(mut response: reqwest::Response) -> Result<Response, Error> {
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
        return Err("回應超過 8 MiB，請縮小範圍或使用其他下載工具".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "資料連線中斷")? {
        if bytes.len() + chunk.len() > MAX_BYTES {
            return Err("回應超過 8 MiB，請縮小範圍或使用其他下載工具".into());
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
        return Err(format!(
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
        )
        .into());
    }
    Ok(Response {
        bytes,
        etag,
        not_modified: false,
        quota_remaining,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification_urls_validate_datasets_endpoints_and_filters() {
        use crate::http::datasets::{Endpoint, Query};
        let query = Query {
            county: Some("63000".into()),
            site: Some("A-1".into()),
        };
        let result = url("aqi_obs", Endpoint::Latest, &query).unwrap();
        assert_eq!(result.path(), "/api/v1/datasets/aqi_obs/latest");
        assert_eq!(result.query(), Some("county=63000&site=A-1"));
        assert!(url("aqi_obs", Endpoint::Sites, &query).is_err());
        assert!(url("aqi_obs", Endpoint::Sites, &Query::default()).is_ok());
        for dataset in [
            "unknown",
            "../aqi_obs",
            "aqi_obs/history",
            "https://example.com",
        ] {
            assert!(url(dataset, Endpoint::Latest, &Query::default()).is_err());
        }
        for county in ["123", "abcde", "63000&site=A"] {
            assert!(
                url(
                    "aqi_obs",
                    Endpoint::Latest,
                    &Query {
                        county: Some(county.into()),
                        site: None
                    }
                )
                .is_err()
            );
        }
        for site in ["", "bad_site", "../A", "A&county=63000", "A\n"] {
            assert!(
                url(
                    "aqi_obs",
                    Endpoint::Latest,
                    &Query {
                        county: None,
                        site: Some(site.into())
                    }
                )
                .is_err()
            );
        }
        for (dataset, has_county, has_sites) in crate::models::DATASETS {
            assert!(url(dataset, Endpoint::Latest, &Query::default()).is_ok());
            assert_eq!(
                url(dataset, Endpoint::Sites, &Query::default()).is_ok(),
                *has_sites
            );
            assert_eq!(
                url(
                    dataset,
                    Endpoint::Latest,
                    &Query {
                        county: Some("63000".into()),
                        site: None
                    }
                )
                .is_ok(),
                *has_county
            );
            assert_eq!(
                url(
                    dataset,
                    Endpoint::Latest,
                    &Query {
                        county: None,
                        site: Some("A".into())
                    }
                )
                .is_ok(),
                *has_sites
            );
        }
    }

    #[tokio::test]
    async fn decode_handles_errors_etag_quota_and_size_limit() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
        };
        for (status, body, extra, expected) in [
            ("200 OK", "{}", "", ""),
            ("304 Not Modified", "", "", ""),
            (
                "400 Bad Request",
                r#"{"error":{"code":"invalid_county"}}"#,
                "",
                "invalid_county",
            ),
            (
                "429 Too Many Requests",
                r#"{"error":{"code":"quota_exceeded"}}"#,
                "Retry-After: 2\r\n",
                "今日請求額度已用完",
            ),
            ("200 OK", "", "Content-Length: 99999999\r\n", "8 MiB"),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let length = if extra.contains("Content-Length") {
                String::new()
            } else {
                format!("Content-Length: {}\r\n", body.len())
            };
            let wire = format!(
                "HTTP/1.1 {status}\r\n{length}{extra}ETag: test\r\nX-RateLimit-Remaining: 99\r\nConnection: close\r\n\r\n{body}"
            );
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut buffer = [0; 4096];
                socket.read(&mut buffer).await.unwrap();
                socket.write_all(wire.as_bytes()).await.unwrap();
            });
            let response = HttpClient::get().client.get(url).send().await.unwrap();
            let result = decode(response).await;
            if expected.is_empty() {
                let result = result.unwrap();
                assert_eq!(result.etag.as_deref(), Some("test"));
                assert_eq!(result.quota_remaining.as_deref(), Some("99"));
                assert_eq!(result.not_modified, status.starts_with("304"));
            } else {
                let error = result.err().unwrap().to_string();
                assert!(
                    error.contains(expected),
                    "{status}: expected {expected}, got {error}"
                );
            }
            server.await.unwrap();
        }
        *COOLDOWN.lock().await = None;
    }

    #[test]
    fn additional_station_endpoints_reject_latest_and_validate_county_support() {
        use crate::http::datasets::{Endpoint, Query};
        for (id, county, _) in crate::models::stations::DATASETS {
            assert!(url(id, Endpoint::Sites, &Query::default()).is_ok());
            let also_latest = crate::models::DATASETS.iter().any(|(d, _, _)| d == id);
            assert_eq!(url(id, Endpoint::Latest, &Query::default()).is_ok(), also_latest, "{id}");
            assert_eq!(
                url(
                    id,
                    Endpoint::Sites,
                    &Query {
                        county: Some("63000".into()),
                        site: None
                    }
                )
                .is_ok(),
                *county
            );
            assert!(
                url(
                    id,
                    Endpoint::Sites,
                    &Query {
                        county: None,
                        site: Some("A".into())
                    }
                )
                .is_err()
            );
        }
        let total = crate::models::DATASETS
            .iter()
            .filter(|(_, _, sites)| *sites)
            .count()
            + crate::models::stations::DATASETS
                .iter()
                .filter(|(id, _, _)| !crate::models::DATASETS.iter().any(|(d, _, _)| d == id))
                .count();
        assert_eq!(total, 20);
    }

    #[test]
    fn only_user_facing_category_commands_are_registered() {
        let commands = crate::commands::all();
        assert!(!commands.iter().any(|c| c.name == "api"));
        let topics = [
            "weather", "disaster", "environment", "energy", "living", "medical", "transport",
            "business", "labor", "agriculture", "land", "facility", "population", "society",
            "election", "tourism",
        ];
        for name in topics {
            assert!(
                commands
                    .iter()
                    .any(|c| c.name == name && !c.subcommands.is_empty()),
                "{name}"
            );
            let count = commands.iter().find(|c| c.name == name).unwrap().subcommands.len();
            assert!(count <= 25, "{name} has {count} subcommands; Discord allows 25");
        }
        let category_datasets: usize = commands
            .iter()
            .filter(|c| topics.contains(&c.name.as_ref()))
            .map(|c| c.subcommands.len())
            .sum();
        assert_eq!(category_datasets, crate::models::DATASETS.len() + 1);
    }
}
