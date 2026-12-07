use twdash_bot::{app, config::Config, logger, notify};
use twdash_core::{auth::store, http::HttpClient};

#[tokio::main]
async fn main() -> Result<(), app::Error> {
    let config = Config::init()?;
    logger::init(config);
    store::init();
    HttpClient::init();
    notify::register(config);
    app::banner::title();
    app::run(config).await
}
