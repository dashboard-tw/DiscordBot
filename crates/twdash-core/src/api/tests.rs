use super::*;
use crate::http::HttpClient;

#[test]
fn classification_urls_validate_datasets_endpoints_and_filters() {
    use crate::datasets::{Endpoint, Query};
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
            // Read the whole request head before answering.
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                let read = socket.read(&mut buffer).await.unwrap();
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
            }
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
    use crate::datasets::{Endpoint, Query};
    for (id, county, _) in crate::models::stations::DATASETS {
        assert!(url(id, Endpoint::Sites, &Query::default()).is_ok());
        let also_latest = crate::models::DATASETS.iter().any(|(d, _, _)| d == id);
        assert_eq!(
            url(id, Endpoint::Latest, &Query::default()).is_ok(),
            also_latest,
            "{id}"
        );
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
fn rejected_queries_are_invalid_errors_with_readable_messages() {
    use crate::{
        Error,
        datasets::{Endpoint, Query},
    };
    let error = url("not_a_dataset", Endpoint::Latest, &Query::default()).unwrap_err();
    assert_eq!(error, Error::invalid("不支援的資料集"));
    let county = Query {
        county: Some("123".into()),
        site: None,
    };
    assert!(matches!(
        url("aqi_obs", Endpoint::Latest, &county),
        Err(Error::Invalid(_))
    ));
    assert_eq!(
        Error::Cooldown(30).to_string(),
        "API 暫停請求，請於 30 秒後重試"
    );
}
