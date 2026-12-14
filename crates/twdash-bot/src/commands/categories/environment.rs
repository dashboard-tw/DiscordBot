use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "環境",
    slash_command,
    subcommands(
        "air_quality",
        "aqi_forecast",
        "reservoir",
        "river_level",
        "river_quality",
        "waste",
        "drought_alert",
        "recycling",
        "aqi_days",
        "pollution_complaint",
        "groundwater_level",
        "land_subsidence"
    )
)]
pub async fn environment(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "空氣品質", slash_command)]
pub async fn air_quality(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "aqi_obs",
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
#[poise::command(rename = "空品預報", slash_command)]
pub async fn aqi_forecast(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "aqi_forecast", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "水庫水情", slash_command)]
pub async fn reservoir(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "reservoir_obs",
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
#[poise::command(rename = "河川水位", slash_command)]
pub async fn river_level(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "river_level",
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
#[poise::command(rename = "河川水質", slash_command)]
pub async fn river_quality(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "river_quality",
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
#[poise::command(rename = "垃圾回收", slash_command)]
pub async fn waste(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "waste", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "枯旱預警", slash_command)]
pub async fn drought_alert(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "drought_alert", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "資源回收量", slash_command)]
pub async fn recycling(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "recycling", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "空品概況", slash_command)]
pub async fn aqi_days(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "aqi_days", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "公害陳情", slash_command)]
pub async fn pollution_complaint(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "pollution_complaint",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "地下水位", slash_command)]
pub async fn groundwater_level(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "groundwater_level",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "地層下陷", slash_command)]
pub async fn land_subsidence(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "land_subsidence", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = environment();
    command.description = Some("環境資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "air_quality" => "查詢空氣品質指標（每小時）",
                "aqi_forecast" => "查詢空氣品質預報（每天三次）",
                "reservoir" => "查詢水庫水情（每小時）",
                "river_level" => "查詢河川即時水位（每 10 分鐘）",
                "river_quality" => "查詢河川水質（河川污染指數）",
                "waste" => "查詢各縣市垃圾與資源回收",
                "drought_alert" => "查詢枯旱預警通報",
                "recycling" => "查詢執行機關資源回收量",
                "aqi_days" => "查詢空氣品質指標（AQI）概況",
                "pollution_complaint" => "查詢公害陳情案件數",
                "groundwater_level" => "查詢地下水位（每日）",
                "land_subsidence" => "查詢地層下陷 GNSS 監測",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
