use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "勞動",
    slash_command,
    subcommands(
        "unemp_county",
        "wage_month",
        "occ_injury",
        "labor_violation",
        "migrant_county"
    )
)]
pub async fn labor(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "失業率", slash_command)]
pub async fn unemp_county(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "unemp_county", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "薪資", slash_command)]
pub async fn wage_month(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "wage_month", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "職業災害", slash_command)]
pub async fn occ_injury(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "occ_injury", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "違反勞動法令", slash_command)]
pub async fn labor_violation(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "labor_violation", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "移工人數", slash_command)]
pub async fn migrant_county(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "migrant_county", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = labor();
    command.description = Some("勞動資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "unemp_county" => "查詢人力資源調查縣市別失業率",
                "wage_month" => "查詢受僱員工每人每月總薪資",
                "occ_injury" => "查詢重大職業災害",
                "labor_violation" => "查詢違反勞動法令事業單位公布名單",
                "migrant_county" => "查詢產業及社福移工人數（各縣市按國籍）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
