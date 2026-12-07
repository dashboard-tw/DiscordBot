use std::sync::OnceLock;
use tracing_subscriber::EnvFilter;

use crate::{config::Config, logger};

static LOGGER: OnceLock<()> = OnceLock::new();

pub fn init(config: &Config) {
    LOGGER.get_or_init(|| {
        let level = config.bot.logging.as_deref().unwrap_or("info");

        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));

        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(true)
            .with_thread_ids(true)
            .init();
    });

    logger::debug!(
        "Logger initialized at level: {}",
        config
            .bot
            .logging
            .as_deref()
            .unwrap_or("info")
            .to_uppercase()
    );
}

pub use tracing::{debug, error, info, trace, warn};
