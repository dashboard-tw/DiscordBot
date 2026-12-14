use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "住宅建設",
    slash_command,
    subcommands("real_estate", "building_permit")
)]
pub async fn land(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "實價登錄", slash_command)]
pub async fn real_estate(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "real_estate", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "建造執照", slash_command)]
pub async fn building_permit(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "building_permit", Endpoint::Latest, None, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = land();
    command.description = Some("住宅與建設資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "real_estate" => "查詢不動產實價登錄（買賣、預售屋、租賃）",
                "building_permit" => "查詢核發建築物建造執照（各縣市每月）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
