use twdash_bot::{bot, cache, config::Config, http::HttpClient, logger, visual::banner};

#[tokio::main]
async fn main() -> Result<(), bot::Error> {
    let config = Config::init()?;
    logger::init(config);
    cache::init();
    HttpClient::init();
    banner::title();
    bot::run(config).await
}
