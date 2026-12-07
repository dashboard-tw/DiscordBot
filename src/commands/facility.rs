use super::datasets::send_dataset;
use crate::bot::{Context, Error};
use crate::http::datasets::Endpoint;
#[poise::command(
    slash_command,
    subcommands("aed", "public_toilet", "library", "sports_venue", "library_county")
)]
pub async fn facility(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(slash_command)]
pub async fn aed(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "aed", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn public_toilet(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "public_toilet", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn library(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "library", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn sports_venue(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "sports_venue", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn library_county(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "library_county", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<crate::bot::Data, Error> {
    let mut command = facility();
    command.description = Some("公共設施資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.name.as_ref() {
                "aed" => "查詢AED 設置地點",
                "public_toilet" => "查詢全國公廁",
                "library" => "查詢公共圖書館",
                "sports_venue" => "查詢全國運動場館",
                "library_county" => "查詢公共圖書館統計（各縣市每年）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
