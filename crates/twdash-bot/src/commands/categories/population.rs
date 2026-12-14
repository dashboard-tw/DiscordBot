use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "人口",
    slash_command,
    subcommands(
        "population_year",
        "vital_month",
        "school",
        "childcare_center",
        "foreign_resident",
        "school_students",
        "dependency",
        "migration_month"
    )
)]
pub async fn population(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "戶數人口", slash_command)]
pub async fn population_year(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "population_year", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "出生死亡婚姻", slash_command)]
pub async fn vital_month(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "vital_month", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "學校名錄", slash_command)]
pub async fn school(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "school", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "托嬰中心", slash_command)]
pub async fn childcare_center(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "childcare_center",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "外僑居留", slash_command)]
pub async fn foreign_resident(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "foreign_resident",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "學生數", slash_command)]
pub async fn school_students(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "school_students", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "扶養比", slash_command)]
pub async fn dependency(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "dependency", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "遷入遷出", slash_command)]
pub async fn migration_month(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "migration_month", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = population();
    command.description = Some("人口資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "population_year" => "查詢各縣市年底戶數與人口數",
                "vital_month" => "查詢各縣市每月出生、死亡、結婚與離婚",
                "school" => "查詢各級學校名錄",
                "childcare_center" => "查詢托嬰中心",
                "foreign_resident" => "查詢各縣市外僑居留人數（按國籍）",
                "school_students" => "查詢各縣市國中小與高中職學生數",
                "dependency" => "查詢各縣市扶養比與老化指數",
                "migration_month" => "查詢各縣市每月遷入與遷出人數",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
