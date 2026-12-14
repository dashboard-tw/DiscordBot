use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "能源",
    slash_command,
    subcommands(
        "power_gen",
        "power_region",
        "power_load",
        "power_peak_daily",
        "power_supply_daily",
        "power_supply_forecast",
        "renewable_month",
        "power_sales",
        "fuel_price",
        "fuel_station",
        "charging",
        "crude_oil",
        "energy_consumption",
        "renewable_county"
    )
)]
pub async fn energy(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "機組發電量", slash_command)]
pub async fn power_gen(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "power_gen",
        if stations.unwrap_or(false) {
            Endpoint::Sites
        } else {
            Endpoint::Latest
        },
        county,
        site,
        page,
    )
    .await
}
#[poise::command(rename = "各區電力", slash_command)]
pub async fn power_region(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "power_region", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "今日用電", slash_command)]
pub async fn power_load(ctx: Context<'_>) -> Result<(), Error> {
    send_dataset(ctx, "power_load", Endpoint::Latest, None, None, None).await
}
#[poise::command(rename = "尖峰備轉", slash_command)]
pub async fn power_peak_daily(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "power_peak_daily", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "電力供需", slash_command)]
pub async fn power_supply_daily(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "power_supply_daily",
        Endpoint::Latest,
        None,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "電力供需預測", slash_command)]
pub async fn power_supply_forecast(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "power_supply_forecast",
        Endpoint::Latest,
        None,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "再生能源發電", slash_command)]
pub async fn renewable_month(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "renewable_month", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "售電量", slash_command)]
pub async fn power_sales(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "power_sales", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "油價", slash_command)]
pub async fn fuel_price(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "fuel_price", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "加油站", slash_command)]
pub async fn fuel_station(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "fuel_station", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "充電站", slash_command)]
pub async fn charging(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "ev_live",
        if stations.unwrap_or(false) {
            Endpoint::Sites
        } else {
            Endpoint::Latest
        },
        county,
        site,
        page,
    )
    .await
}
#[poise::command(rename = "國際原油", slash_command)]
pub async fn crude_oil(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "crude_oil", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "能源消費", slash_command)]
pub async fn energy_consumption(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "energy_consumption",
        Endpoint::Latest,
        None,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "再生能源躉購", slash_command)]
pub async fn renewable_county(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "renewable_county",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = energy();
    command.description = Some("能源資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "power_gen" => "查詢各機組發電量（每 10 分鐘）",
                "power_region" => "查詢各區發電與用電（每 10 分鐘）",
                "power_load" => "查詢今日用電量與供電能力（每 10 分鐘）",
                "power_peak_daily" => "查詢昨日尖峰備轉（每天）",
                "power_supply_daily" => "查詢過去電力供需（每日）",
                "power_supply_forecast" => "查詢未來二個月電力供需預測",
                "renewable_month" => "查詢再生能源每月發電量",
                "power_sales" => "查詢各縣市各部門售電量",
                "fuel_price" => "查詢中油汽柴油參考牌價（每週）",
                "fuel_station" => "查詢台灣中油加油站",
                "charging" => "查詢電動車充電站即時狀態",
                "crude_oil" => "查詢國際原油價格",
                "energy_consumption" => "查詢國內能源消費",
                "renewable_county" => "查詢各縣市再生能源躉購容量與購電量（每年）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
