use super::datasets::send_dataset;
use crate::bot::{Context, Error};
use crate::http::datasets::Endpoint;
#[poise::command(
    slash_command,
    subcommands(
        "shelter_animal",
        "shelter_stats",
        "crime_month",
        "low_income",
        "welfare_facility",
        "parental_leave",
        "protection_case",
        "elder_home_county",
        "drug_prosecution_month"
    )
)]
pub async fn society(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(slash_command)]
pub async fn shelter_animal(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "shelter_animal", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn shelter_stats(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "shelter_stats", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn crime_month(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "crime_month", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn low_income(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "low_income", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn welfare_facility(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "welfare_facility",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(slash_command)]
pub async fn parental_leave(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "parental_leave", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn protection_case(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "protection_case", Endpoint::Latest, county, None, page).await
}
#[poise::command(slash_command)]
pub async fn elder_home_county(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "elder_home_county", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn drug_prosecution_month(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "drug_prosecution_month",
        Endpoint::Latest,
        None,
        None,
        page,
    )
    .await
}
pub fn command() -> poise::Command<crate::bot::Data, Error> {
    let mut command = society();
    command.description = Some("社會資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.name.as_ref() {
                "shelter_animal" => "查詢公立動物收容所開放認養動物",
                "shelter_stats" => "查詢全國公立動物收容所收容處理情形統計",
                "crime_month" => "查詢各縣市每月刑事案件發生件數",
                "low_income" => "查詢低收入戶及中低收入戶戶數與人數",
                "welfare_facility" => "查詢社會福利機構",
                "parental_leave" => "查詢就業保險育嬰留職停薪津貼核付人數（按性別）",
                "protection_case" => "查詢家庭暴力與兒少保護通報（按縣市、性別、關係）",
                "elder_home_county" => "查詢老人福利機構床位與收容人數（各縣市）",
                "drug_prosecution_month" => "查詢地方檢察署毒品案件偵查終結件數",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
