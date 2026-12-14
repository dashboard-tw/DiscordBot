use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "民生",
    slash_command,
    subcommands("water_outage", "water_outage_taipei", "power_outage", "water_use")
)]
pub async fn living(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "停水資訊", slash_command)]
pub async fn water_outage(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "water_outage", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "臺北停水", slash_command)]
pub async fn water_outage_taipei(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "water_outage_taipei",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "停電資訊", slash_command)]
pub async fn power_outage(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "power_outage", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "生活用水量", slash_command)]
pub async fn water_use(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "water_use", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = living();
    command.description = Some("民生資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "water_outage" => "查詢台灣自來水停水資訊",
                "water_outage_taipei" => "查詢臺北自來水停水公告",
                "power_outage" => "查詢台電停電資訊（災害期間）",
                "water_use" => "查詢自來水生活用水量",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
