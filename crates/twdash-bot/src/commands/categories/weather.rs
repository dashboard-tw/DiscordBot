use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use crate::commands::stations::stations;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "天氣",
    slash_command,
    subcommands(
        "uv",
        "rain",
        "observation",
        "forecast",
        "radar_image",
        "satellite_image",
        "radar_layer",
        "cloud_layer",
        "wind_layer",
        "town_forecast",
        "town_forecast_week",
        "tide_forecast",
        "sun_moon",
        "health_weather",
        "climate",
        "marine_obs",
        "stations"
    )
)]
pub async fn weather(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "紫外線", slash_command)]
pub async fn uv(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "uv_obs",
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
#[poise::command(rename = "雨量", slash_command)]
pub async fn rain(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "rain_obs",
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
#[poise::command(rename = "天氣觀測", slash_command)]
pub async fn observation(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "weather_obs",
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
#[poise::command(rename = "天氣預報", slash_command)]
pub async fn forecast(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "county_forecast", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "雷達回波圖", slash_command)]
pub async fn radar_image(ctx: Context<'_>) -> Result<(), Error> {
    send_dataset(ctx, "radar_image", Endpoint::Latest, None, None, None).await
}
#[poise::command(rename = "衛星雲圖", slash_command)]
pub async fn satellite_image(ctx: Context<'_>) -> Result<(), Error> {
    send_dataset(ctx, "satellite_image", Endpoint::Latest, None, None, None).await
}
#[poise::command(rename = "雷達回波圖層", slash_command)]
pub async fn radar_layer(ctx: Context<'_>) -> Result<(), Error> {
    send_dataset(ctx, "radar_layer", Endpoint::Latest, None, None, None).await
}
#[poise::command(rename = "動態雲圖", slash_command)]
pub async fn cloud_layer(ctx: Context<'_>) -> Result<(), Error> {
    send_dataset(ctx, "cloud_layer", Endpoint::Latest, None, None, None).await
}
#[poise::command(rename = "風場", slash_command)]
pub async fn wind_layer(ctx: Context<'_>) -> Result<(), Error> {
    send_dataset(ctx, "wind_layer", Endpoint::Latest, None, None, None).await
}
#[poise::command(rename = "鄉鎮預報", slash_command)]
pub async fn town_forecast(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "town_forecast",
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
#[poise::command(rename = "鄉鎮一週預報", slash_command)]
pub async fn town_forecast_week(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "town_forecast_week",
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
#[poise::command(rename = "潮汐預報", slash_command)]
pub async fn tide_forecast(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "tide_forecast",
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
#[poise::command(rename = "日月出沒", slash_command)]
pub async fn sun_moon(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "sun_moon", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "健康氣象", slash_command)]
pub async fn health_weather(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "health_weather",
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
#[poise::command(rename = "氣候", slash_command)]
pub async fn climate(
    ctx: Context<'_>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "climate",
        if stations.unwrap_or(false) {
            Endpoint::Sites
        } else {
            Endpoint::Latest
        },
        None,
        site,
        page,
    )
    .await
}
#[poise::command(rename = "海況監測", slash_command)]
pub async fn marine_obs(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "marine_obs",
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
pub fn command() -> poise::Command<Data, Error> {
    let mut command = weather();
    command.description = Some("天氣資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "uv" => "查詢紫外線指數（每小時）",
                "rain" => "查詢雨量（每 10 分鐘）",
                "observation" => "查詢天氣觀測（氣溫、濕度、風）",
                "forecast" => "查詢縣市 36 小時天氣預報",
                "radar_image" => "查詢雷達合成回波圖（臺灣）",
                "satellite_image" => "查詢衛星雲圖（東亞紅外線彩色）",
                "radar_layer" => "查詢雷達回波地圖圖層",
                "cloud_layer" => "查詢動態雲圖（向日葵衛星紅外線）",
                "wind_layer" => "查詢風場（數值預報 10 公尺風）",
                "town_forecast" => "查詢鄉鎮 3 天天氣預報",
                "town_forecast_week" => "查詢鄉鎮一週天氣預報",
                "tide_forecast" => "查詢潮汐預報",
                "sun_moon" => "查詢日出日沒及月出月沒時刻",
                "health_weather" => "查詢健康氣象（熱傷害、冷傷害、溫差提醒）",
                "climate" => "查詢氣象站平年值與今年每日雨量",
                "marine_obs" => "查詢浮標站與潮位站海況監測",
                "stations" => "查詢氣候、健康氣象、海況、潮汐與鄉鎮預報的測站清單",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
