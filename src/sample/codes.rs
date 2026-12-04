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
    download_url: Option<String>,
}

pub async fn get_code(language: &str) -> Result<String, Error> {
    let cache_key = format!("{}-code", language);

    if let Some(CacheValue::Text(code)) = cache::get_value(&cache_key).await {
        logger::debug!("Get {} from cache", cache_key);
        return Ok(code);
    }

    let code = _get_code(language).await?;

    cache::set_value(
        &cache_key,
        CacheValue::Text(code.clone()),
    ).await;

    Ok(code)
}

async fn _get_code(language: &str) -> Result<String, Error> {
    let base_url = format!("https://api.github.com/repos/dashboard-tw/SampleCode/contents/{}?ref=main", language);

    let client = &HttpClient::get().client;

    let response = client
        .get(&base_url)
        .send()
        .await?
        .error_for_status()?;

    let files = response.json::<Vec<GithubData>>().await?;

    let mut result = String::new();

    for file in files {
        if file.ftype != "file" {
            continue;
        }

        let Some(download_url) = file.download_url else {
            continue;
        };

        let content = client
            .get(&download_url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        result.push_str(&format!(
            "// {}\n{}\n\n",
            file.name,
            content
        ));
    }

    logger::debug!("Fetched code for {}", language);

    Ok(result)
}