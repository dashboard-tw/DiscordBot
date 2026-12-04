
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

    if let Some(CacheValue::Text(code)) =
        cache::get_value(&cache_key).await
    {
        logger::debug!("Get {} from cache", cache_key);
        return Ok(code);
    }

    let code = _get_code(language).await?;

    cache::set_value(
        &cache_key,
        CacheValue::Text(code.clone()),
    )
    .await;

    Ok(code)
}

async fn _get_code(language: &str) -> Result<String, Error> {
    let client = &HttpClient::get().client;

    let path = if language.eq_ignore_ascii_case("rust") {
        "rust/src".to_string()
    } else {
        language.to_string()
    };

    let mut result = String::new();

    fetch_directory(client, &path, &mut result).await?;

    logger::debug!("Fetched code for {}", language);

    Ok(result)
}

async fn fetch_directory(
    client: &reqwest::Client,
    path: &str,
    result: &mut String,
) -> Result<(), Error> {
    let url = format!(
        "https://api.github.com/repos/dashboard-tw/SampleCode/contents/{}?ref=main",
        path
    );

    let response = client
        .get(&url)
        .send()
        .await?
        .error_for_status()?;

    let files = response
        .json::<Vec<GithubData>>()
        .await?;

    const IGNORE_FILES: &[&str] = &[
        "cargo.toml",
        "cargo.lock",
        "readme.md",
        ".gitignore",
        "__pycache__",
        "target",
    ];

    for file in files {
        let file_path = format!("{}/{}", path, file.name);

        if IGNORE_FILES
            .iter()
            .any(|name| file.name.eq_ignore_ascii_case(name))
        {
            continue;
        }

        match file.ftype.as_str() {
            "dir" => {
                logger::debug!("Searching directory: {}", file_path);

                Box::pin(fetch_directory(
                    client,
                    &file_path,
                    result,
                ))
                .await?;
            }

            "file" => {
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

                logger::debug!("Fetched file: {}", file_path);

                result.push_str(&format!(
                    "// {}\n{}\n\n",
                    file_path,
                    content
                ));
            }

            _ => {}
        }
    }

    Ok(())
}
