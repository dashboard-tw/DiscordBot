//! Messages to the operators' Discord webhook.

pub mod token;
pub mod webhook;

use crate::config::Config;

/// Hooks notifications into the data layer's events.
pub fn register(config: &'static Config) {
    if let Some(url) = config.bot.webhook_url.as_deref() {
        token::register(url);
    }
}
