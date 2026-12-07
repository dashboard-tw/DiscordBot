//! Posts each API token refresh to the webhook, with the token masked.

use poise::serenity_prelude::CreateEmbed;
use twdash_core::auth::token::{self, Refreshed};

use super::webhook::WebhookPayload;
use crate::logger;

/// How long after a refresh the scheduled task refreshes again.
const NEXT_REFRESH_SECONDS: u64 = 82_800;

pub fn embed(refreshed: &Refreshed) -> CreateEmbed {
    CreateEmbed::new()
        .title("Token刷新")
        .colour(0x1B96DE)
        .field("過期時間", format!("<t:{}:R>", refreshed.expires_at), true)
        .field(
            "更新時間",
            format!("<t:{}:R>", now() + NEXT_REFRESH_SECONDS),
            true,
        )
        .field(
            "原始回應",
            format!(
                "```text
{}
```",
                refreshed.message
            ),
            false,
        )
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn register(url: &'static str) {
    token::on_refresh(move |refreshed| {
        tokio::spawn(async move {
            if let Err(error) = WebhookPayload::new()
                .embed(embed(&refreshed))
                .send(url)
                .await
            {
                logger::error!("Token refresh webhook notification failed: {error}");
            }
        });
    });
}
