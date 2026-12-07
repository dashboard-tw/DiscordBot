//! Dataset URLs, checked against the generated catalog before anything is sent.

use reqwest::Url;

use crate::{
    Error,
    config::BASE_URL,
    datasets::{Endpoint, Query},
};

/// The URL for one dataset query, or why the query is not allowed.
pub fn url(dataset: &str, endpoint: Endpoint, query: &Query) -> Result<Url, Error> {
    let station_only = crate::models::stations::DATASETS
        .iter()
        .any(|(id, _, _)| *id == dataset)
        && !crate::models::DATASETS
            .iter()
            .any(|(id, _, _)| *id == dataset);
    if station_only && endpoint != Endpoint::Sites {
        return Err(Error::invalid("此資料集目前僅提供測站清單查詢"));
    }
    let (_, has_county, has_sites) = crate::models::DATASETS
        .iter()
        .chain(crate::models::stations::DATASETS.iter())
        .find(|(id, _, _)| *id == dataset)
        .ok_or_else(|| Error::invalid("不支援的資料集"))?;
    if endpoint == Endpoint::Sites && !has_sites {
        return Err(Error::invalid("此資料集不提供測站清單"));
    }
    let mut url = Url::parse(&format!(
        "{}/datasets/{}/{}",
        BASE_URL.trim_end_matches('/'),
        dataset,
        endpoint.as_str()
    ))
    .map_err(|_| Error::internal("Invalid dataset URL"))?;
    if let Some(county) = &query.county {
        if !has_county || county.len() != 5 || !county.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::invalid(
                "此資料集不支援縣市篩選，或縣市代碼不是五位數字",
            ));
        }
        url.query_pairs_mut().append_pair("county", county);
    }
    if let Some(site) = &query.site {
        if !has_sites || endpoint == Endpoint::Sites {
            return Err(Error::invalid("此查詢不支援測站篩選"));
        }
        if site.is_empty()
            || site.len() > 40
            || !site.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(Error::invalid("測站代碼須為 1–40 個英數字或連字號"));
        }
        url.query_pairs_mut().append_pair("site", site);
    }
    Ok(url)
}
