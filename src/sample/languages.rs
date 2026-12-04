use crate::{
    logger,
    bot::Error,
    cache::{self, CacheValue},
    http::HttpClient,
};

#[derive(Clone, Debug, serde::Deserialize)]
struct GithubData {
    name: String,
    #[serde(rename = "type")]
    ftype: String,
}

pub async fn get_languages() -> Result<Vec<String>, Error> {
    if let Some(CacheValue::Text(json_str)) = cache::get_value("languages").await {
        if let Ok(cached_languages) = serde_json::from_str::<Vec<String>>(&json_str) {
            logger::debug!("Get {} data from cache", cached_languages.len());
            return Ok(cached_languages);
        }
    }

    let languages = _get_languages().await?;
    if let Ok(json_str) = serde_json::to_string(&languages) {
        cache::set_value("languages", CacheValue::Text(json_str)).await;
    }

    Ok(languages)
}

async fn _get_languages() -> Result<Vec<String>, Error> {
    let url = "https://api.github.com/repos/dashboard-tw/SampleCode/contents/";
    let response = HttpClient::get()
        .client
        .get(url)
        .send()
        .await?
        .error_for_status()?;

    let formatted_data = response.json::<Vec<GithubData>>().await?;
    logger::debug!("Fetched {} data from github", formatted_data.len());
    let languages = formatted_data
        .into_iter()
        .filter(|item| item.ftype == "dir")
        .map(|item| item.name)
        .collect();

    Ok(languages)
}
