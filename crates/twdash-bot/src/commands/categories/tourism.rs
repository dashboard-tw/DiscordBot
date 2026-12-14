use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "觀光",
    slash_command,
    subcommands(
        "tourism_attraction",
        "tourism_hotel",
        "visitor_arrival",
        "tourism_spot_visitors"
    )
)]
pub async fn tourism(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "觀光景點", slash_command)]
pub async fn tourism_attraction(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "tourism_attraction",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "旅館民宿", slash_command)]
pub async fn tourism_hotel(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "tourism_hotel", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "來台旅客", slash_command)]
pub async fn visitor_arrival(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "visitor_arrival", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "遊憩據點人次", slash_command)]
pub async fn tourism_spot_visitors(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "tourism_spot_visitors",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = tourism();
    command.description = Some("觀光資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "tourism_attraction" => "查詢觀光景點",
                "tourism_hotel" => "查詢旅館民宿",
                "visitor_arrival" => "查詢來台旅客人次（按國籍，每年）",
                "tourism_spot_visitors" => "查詢主要觀光遊憩據點遊客人次（每月）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
