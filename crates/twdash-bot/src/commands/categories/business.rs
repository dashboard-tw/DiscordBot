use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "經濟",
    slash_command,
    subcommands(
        "econ_indicator",
        "income_town",
        "tax_revenue",
        "company_county",
        "market_daily",
        "trade",
        "industry_stat",
        "cpi",
        "business_count",
        "invoice_prize_county"
    )
)]
pub async fn business(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "經濟指標", slash_command)]
pub async fn econ_indicator(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "econ_indicator", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "鄉鎮所得", slash_command)]
pub async fn income_town(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "income_town", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "賦稅收入", slash_command)]
pub async fn tax_revenue(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "tax_revenue", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "公司登記", slash_command)]
pub async fn company_county(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "company_county", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "匯率股價", slash_command)]
pub async fn market_daily(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "market_daily", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "進出口貿易", slash_command)]
pub async fn trade(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "trade", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "工業生產", slash_command)]
pub async fn industry_stat(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "industry_stat", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "消費者物價", slash_command)]
pub async fn cpi(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "cpi", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "營利事業家數", slash_command)]
pub async fn business_count(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "business_count", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "發票中獎", slash_command)]
pub async fn invoice_prize_county(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "invoice_prize_county",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = business();
    command.description = Some("經濟資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "econ_indicator" => "查詢經濟指標（消費者物價、失業率、景氣對策信號）",
                "income_town" => "查詢綜合所得稅所得總額（各鄉鎮市區）",
                "tax_revenue" => "查詢全國賦稅收入實徵淨額（按稅目、按地區）",
                "company_county" => "查詢公司登記家數異動（各縣市每月）",
                "market_daily" => "查詢新台幣匯率與加權股價指數（每日）",
                "trade" => "查詢進出口貿易值（總額與主要國家）",
                "industry_stat" => "查詢工業生產指數與外銷訂單",
                "cpi" => "查詢消費者物價基本分類指數",
                "business_count" => "查詢各縣市營利事業家數",
                "invoice_prize_county" => "查詢電子發票各縣市中獎張數（每期）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
