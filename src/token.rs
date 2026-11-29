use poise::serenity_prelude as serenity;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    bot::Error,
    cache::{self, TokenAnswer},
    config::{self, Config},
    http::{HttpClient, webhook::WebhookPayload},
    logger,
};

static TOKEN_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub async fn access_token() -> Result<String, Error> {
    let _guard = TOKEN_LOCK.lock().await;
    {
        let shared = cache::get();
        let cached = shared.read().await;
        if let (Some(token), Some(updated)) = (&cached.token, cached.token_updated_at) {
            if updated.elapsed().as_secs() < token.expires_in.saturating_sub(60) {
                return Ok(token.access_token.clone());
            }
        }
    }
    Ok(refresh_token_from(Config::get(), config::BASE_URL).await?.access_token)
}

pub async fn fetch_token(config: &Config) -> Result<TokenAnswer, Error> {
    fetch_token_from(config, config::BASE_URL).await
}

async fn fetch_token_from(config: &Config, base_url: &str) -> Result<TokenAnswer, Error> {
    let response = HttpClient::get()
        .client
        .post(format!("{}/auth/token", base_url.trim_end_matches('/')))
        .timeout(std::time::Duration::from_secs(30))
        .form(&[
            ("grant_type", "client_credentials"),
            ("client_id", config.bot.client_config.id.as_str()),
            ("client_secret", config.bot.client_config.secret.as_str()),
        ])
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("Failed to get token: HTTP {}", response.status()).into());
    }

    let token = response.json::<TokenAnswer>().await?;
    if token.access_token.trim().is_empty() || token.expires_in == 0 {
        return Err("Token response contains an empty token or zero lifetime".into());
    }
    Ok(token)
}

pub async fn refresh_token(config: &Config) -> Result<TokenAnswer, Error> {
    let _guard = TOKEN_LOCK.lock().await;
    refresh_token_from(config, config::BASE_URL).await
}

pub async fn renew_rejected(rejected: &str) -> Result<String, Error> {
    let _guard = TOKEN_LOCK.lock().await;
    if let Some(token) = &cache::get().read().await.token {
        if token.access_token != rejected {
            return Ok(token.access_token.clone());
        }
    }
    Ok(refresh_token_from(Config::get(), config::BASE_URL).await?.access_token)
}

async fn refresh_token_from(config: &Config, base_url: &str) -> Result<TokenAnswer, Error> {
    let token = fetch_token_from(config, base_url).await?;
    cache::update_token(&token.access_token, token.expires_in).await?;
    let message = refresh_notification(&token);
    logger::info!("{message}");
    if let Some(url) = config.bot.webhook_url.as_deref() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System time error")
            .as_secs();

        let relative_md_expires_in = format!("<t:{}:R>", now + &token.expires_in);
        let relative_md_update_in = format!("<t:{}:R>", now + 82800);

        let embed = serenity::CreateEmbed::new().title("Token刷新").colour(0x1B96DE)
            .field("過期時間", format!("{}", relative_md_expires_in), true)
            .field("更新時間", format!("{}", relative_md_update_in), true)
            .field("原始回應", format!("```text\n{message}\n```"), false);
        if let Err(error) = WebhookPayload::new().embed(embed).send(url).await {
            logger::error!("Token refresh webhook notification failed: {error}");
        }
    }
    Ok(token)
}

fn mask_token(token: &str) -> String {
    let length = token.chars().count();
    let visible = if length > 4 { 4 } else { 0 };
    token.chars().take(visible).collect::<String>() + &"*".repeat(length - visible)
}

fn refresh_notification(token: &TokenAnswer) -> String {
    format!("Token refreshed: {} | expires in {} seconds", mask_token(&token.access_token), token.expires_in)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_mask_only_exposes_prefix_and_hides_short_tokens() {
        assert_eq!(mask_token("abcdefghij"), "abcd******");
        assert_eq!(mask_token("abcde"), "abcd*");
        assert_eq!(mask_token("abcd"), "****");
        assert_eq!(mask_token("a"), "*");
        assert_eq!(mask_token(""), "");
        assert_eq!(mask_token("甲乙丙丁戊己"), "甲乙丙丁**");
    }

    #[test]
    fn refresh_log_and_webhook_message_never_include_full_token() {
        let token: TokenAnswer = serde_json::from_value(serde_json::json!({
            "access_token": "abcd-secret-token", "expires_in": 3600, "token_type": "Bearer",
        })).unwrap();
        let message = refresh_notification(&token);
        assert!(message.contains("abcd*************"));
        assert!(message.contains("3600"));
        assert!(!message.contains(&token.access_token));
        assert!(!message.contains("secret"));
    }
}
