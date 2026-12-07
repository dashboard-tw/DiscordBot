use super::datasets::send_dataset;
use crate::bot::{Context, Error};
use crate::http::datasets::Endpoint;
#[poise::command(
    slash_command,
    subcommands(
        "farm_price",
        "poultry_price",
        "hog_trade",
        "crop_output",
        "fishery",
        "agri_disaster_crop"
    )
)]
pub async fn agriculture(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(slash_command)]
pub async fn farm_price(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "farm_price", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn poultry_price(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "poultry_price", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn hog_trade(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "hog_trade", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn crop_output(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "crop_output", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn fishery(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "fishery", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn agri_disaster_crop(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "agri_disaster_crop",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
pub fn command() -> poise::Command<crate::bot::Data, Error> {
    let mut command = agriculture();
    command.description = Some("農業資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.name.as_ref() {
                "farm_price" => "查詢果菜花卉批發市場交易行情",
                "poultry_price" => "查詢家禽交易行情（雞蛋、白肉雞）",
                "hog_trade" => "查詢毛豬交易行情",
                "crop_output" => "查詢農產品生產量值（每年）",
                "fishery" => "查詢漁業生產量（按縣市、漁業別）",
                "agri_disaster_crop" => "查詢農作物災害損失（按災害、縣市、作物）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
