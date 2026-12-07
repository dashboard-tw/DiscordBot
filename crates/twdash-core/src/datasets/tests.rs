use super::{
    backoff::{BASE_BACKOFF, MAX_BACKOFF, backoff, jitter},
    client::{DatasetClient, DatasetResponse, MAX_ENTRIES},
    entry::Fetched,
    query::{Endpoint, Key, Query},
    ttl::{DEFAULT_TTL, MAX_TTL, MIN_TTL, SITES_TTL, cache_ttl},
};
use crate::Error;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

fn key(site: &str) -> Key {
    Key {
        dataset: "weather_obs".into(),
        endpoint: Endpoint::Latest,
        query: Query {
            county: Some("63000".into()),
            site: Some(site.into()),
        },
    }
}

fn body(value: Value) -> Result<Fetched, Error> {
    Ok(Fetched::Body(value, None))
}

async fn expire(client: &DatasetClient, key: &Key) {
    let entry = client.entries.lock().await.get(key).unwrap().clone();
    entry.lock().await.completed = Some(Instant::now() - SITES_TTL);
}

/// Ends the backoff so the next request may fetch again.
async fn end_backoff(client: &DatasetClient, key: &Key) {
    let entry = client.entries.lock().await.get(key).unwrap().clone();
    entry.lock().await.retry_at = Some(Instant::now());
}

#[tokio::test]
async fn successful_queries_are_cached_and_filters_are_isolated() {
    let client = DatasetClient::default();
    let first: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async {
            body(json!({"data": [{"temp_c": 25}]}))
        })
        .await
        .unwrap();
    assert!(!first.cached);
    let cached: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { panic!("cache hit must not fetch") })
        .await
        .unwrap();
    assert!(cached.cached);
    assert_eq!(first.body, cached.body);
    let other: DatasetResponse<Value> = client
        .request_with(key("B"), |_| async { body(json!({"data": []})) })
        .await
        .unwrap();
    assert!(!other.cached);
}

#[tokio::test]
async fn expired_queries_refresh_and_failures_are_retried() {
    let client = DatasetClient::default();
    let failed = client
        .request_with::<Value, _, _>(key("A"), |_| async { Err(Error::upstream("test failure")) })
        .await;
    assert!(failed.is_err());
    let waiting = client
        .request_with::<Value, _, _>(key("A"), |_| async { panic!("no fetch during backoff") })
        .await;
    assert_eq!(waiting.err().unwrap().to_string(), "test failure");
    end_backoff(&client, &key("A")).await;
    let recovered: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { body(json!({"data": [1]})) })
        .await
        .unwrap();
    assert!(!recovered.cached);
    expire(&client, &key("A")).await;
    let updated: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { body(json!({"data": [2]})) })
        .await
        .unwrap();
    assert!(!updated.cached);
    assert_eq!(updated.body["data"][0], 2);
}

#[tokio::test]
async fn versions_change_only_with_new_data() {
    let client = DatasetClient::default();
    let first: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { body(json!({"data": [1]})) })
        .await
        .unwrap();
    assert_ne!(first.version, 0);
    let cached: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { panic!("cache hit") })
        .await
        .unwrap();
    assert_eq!(cached.version, first.version);
    expire(&client, &key("A")).await;
    let revalidated: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { Ok(Fetched::NotModified) })
        .await
        .unwrap();
    assert_eq!(revalidated.version, first.version, "304 keeps the version");
    expire(&client, &key("A")).await;
    let stale: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { Err(Error::upstream("down")) })
        .await
        .unwrap();
    assert_eq!(
        stale.version, first.version,
        "the stale copy keeps its version"
    );
    end_backoff(&client, &key("A")).await;
    let changed: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { body(json!({"data": [2]})) })
        .await
        .unwrap();
    assert_ne!(changed.version, first.version, "new data, new version");
    let other: DatasetResponse<Value> = client
        .request_with(key("B"), |_| async { body(json!({"data": [2]})) })
        .await
        .unwrap();
    assert_ne!(
        other.version, changed.version,
        "versions are unique across queries"
    );
}

#[tokio::test]
async fn expired_queries_revalidate_with_their_etag() {
    let client = DatasetClient::default();
    let _: DatasetResponse<Value> = client
        .request_with(key("A"), |etag| async move {
            assert_eq!(etag, None, "nothing cached yet");
            Ok(Fetched::Body(json!({"data": [1]}), Some("\"v1\"".into())))
        })
        .await
        .unwrap();
    expire(&client, &key("A")).await;
    let same: DatasetResponse<Value> = client
        .request_with(key("A"), |etag| async move {
            assert_eq!(etag.as_deref(), Some("\"v1\""));
            Ok(Fetched::NotModified)
        })
        .await
        .unwrap();
    assert_eq!(same.body["data"][0], 1, "304 reuses the cached body");
    let fresh: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async {
            panic!("revalidated copy is fresh again")
        })
        .await
        .unwrap();
    assert!(fresh.cached);

    // A failed refresh serves the old copy and keeps its ETag for the next attempt.
    expire(&client, &key("A")).await;
    let stale: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { Err(Error::upstream("down")) })
        .await
        .unwrap();
    assert!(stale.stale && stale.cached);
    assert_eq!(stale.body["data"][0], 1);
    end_backoff(&client, &key("A")).await;
    let again: DatasetResponse<Value> = client
        .request_with(key("A"), |etag| async move {
            assert_eq!(etag.as_deref(), Some("\"v1\""));
            Ok(Fetched::NotModified)
        })
        .await
        .unwrap();
    assert_eq!(again.body["data"][0], 1);
}

#[tokio::test]
async fn failures_back_off_and_serve_the_last_good_copy() {
    let client = DatasetClient::default();
    let _: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { body(json!({"data": [1]})) })
        .await
        .unwrap();
    for round in 1..=3 {
        expire(&client, &key("A")).await;
        end_backoff(&client, &key("A")).await;
        let stale: DatasetResponse<Value> = client
            .request_with(key("A"), |_| async { Err(Error::upstream("503")) })
            .await
            .unwrap();
        assert!(stale.stale, "round {round}");
        let entry = client.entries.lock().await.get(&key("A")).unwrap().clone();
        let entry = entry.lock().await;
        assert_eq!(entry.failures, round);
        let wait = entry.retry_at.unwrap() - Instant::now();
        let base = backoff(round);
        assert!(
            wait > base.mul_f64(0.8) - Duration::from_secs(1) && wait <= base.mul_f64(1.2),
            "round {round}: {wait:?}"
        );
    }
    // During the backoff nothing is fetched and the old copy is served.
    let waiting: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { panic!("no fetch during backoff") })
        .await
        .unwrap();
    assert!(waiting.stale);
    // Success clears the failure count.
    end_backoff(&client, &key("A")).await;
    let fresh: DatasetResponse<Value> = client
        .request_with(key("A"), |_| async { body(json!({"data": [2]})) })
        .await
        .unwrap();
    assert!(!fresh.stale && !fresh.cached);
    let entry = client.entries.lock().await.get(&key("A")).unwrap().clone();
    assert_eq!(entry.lock().await.failures, 0);
}

#[test]
fn backoff_doubles_up_to_a_limit() {
    assert_eq!(backoff(1), BASE_BACKOFF);
    assert_eq!(backoff(2), BASE_BACKOFF * 2);
    assert_eq!(backoff(4), BASE_BACKOFF * 8);
    assert_eq!(backoff(100), MAX_BACKOFF);
}

#[test]
fn jitter_spreads_waits_within_a_fifth() {
    let base = Duration::from_secs(100);
    let waits: Vec<Duration> = (0..200).map(|i| jitter(base, i)).collect();
    assert!(
        waits
            .iter()
            .all(|w| (Duration::from_secs(80)..=Duration::from_secs(120)).contains(w))
    );
    let first = waits[0];
    assert!(
        waits.iter().any(|w| *w != first),
        "waits must not all be equal"
    );
}

#[tokio::test]
async fn a_full_cache_makes_room_instead_of_failing() {
    let client = DatasetClient::default();
    for i in 0..MAX_ENTRIES {
        let _: DatasetResponse<Value> = client
            .request_with(key(&i.to_string()), |_| async { body(json!({"data": []})) })
            .await
            .unwrap();
    }
    assert_eq!(client.entries.lock().await.len(), MAX_ENTRIES);
    // Everything is still fresh, so the least recently answered queries give way.
    let new: DatasetResponse<Value> = client
        .request_with(key("new"), |_| async { body(json!({"data": [1]})) })
        .await
        .unwrap();
    assert!(!new.cached);
    let entries = client.entries.lock().await;
    assert!(entries.len() <= MAX_ENTRIES);
    assert!(entries.contains_key(&key("new")));
    assert!(
        !entries.contains_key(&key("0")),
        "the oldest query is dropped first"
    );
    assert!(
        entries.contains_key(&key(&(MAX_ENTRIES - 1).to_string())),
        "recent queries stay"
    );
}

#[test]
fn lifetimes_follow_each_datasets_update_interval() {
    assert_eq!(
        cache_ttl("aqi_obs", Endpoint::Latest),
        Duration::from_secs(900),
        "hourly data"
    );
    assert_eq!(
        cache_ttl("real_estate", Endpoint::Latest),
        MAX_TTL,
        "quarterly data"
    );
    assert_eq!(cache_ttl("aqi_obs", Endpoint::Sites), SITES_TTL);
    assert_eq!(cache_ttl("not_in_catalog", Endpoint::Latest), DEFAULT_TTL);
    for (dataset, _, _) in crate::models::DATASETS {
        let ttl = cache_ttl(dataset, Endpoint::Latest);
        assert!(
            (MIN_TTL..=MAX_TTL).contains(&ttl) || ttl == DEFAULT_TTL,
            "{dataset}"
        );
    }
}

#[tokio::test]
async fn concurrent_identical_queries_fetch_once() {
    let client = DatasetClient::default();
    let first = client.request_with::<Value, _, _>(key("A"), |_| async {
        tokio::task::yield_now().await;
        body(json!({"data": []}))
    });
    let second =
        client.request_with::<Value, _, _>(key("A"), |_| async { panic!("duplicate fetch") });
    let (first, second) = tokio::join!(first, second);
    assert!(!first.unwrap().cached);
    assert!(second.unwrap().cached);
}
