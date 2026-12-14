use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "公共設施",
    slash_command,
    subcommands("aed", "public_toilet", "library", "sports_venue", "library_county")
)]
pub async fn facility(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "aed", slash_command)]
pub async fn aed(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "aed", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "公廁", slash_command)]
pub async fn public_toilet(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "public_toilet", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "圖書館", slash_command)]
pub async fn library(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "library", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "運動場館", slash_command)]
pub async fn sports_venue(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "sports_venue", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "圖書館統計", slash_command)]
pub async fn library_county(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "library_county", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = facility();
    command.description = Some("公共設施資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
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
