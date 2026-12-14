use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "交通",
    slash_command,
    subcommands(
        "freeway_traffic",
        "rail_alert",
        "train",
        "bike",
        "flight",
        "traffic_accident",
        "car_park",
        "bus_stop",
        "vehicle_county",
        "traffic_enforcement"
    )
)]
pub async fn transport(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "國道路況", slash_command)]
pub async fn freeway_traffic(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "freeway_traffic",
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
#[poise::command(rename = "鐵路通阻", slash_command)]
pub async fn rail_alert(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "rail_alert", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "臺鐵列車", slash_command)]
pub async fn train(
    ctx: Context<'_>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "tra_live",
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
#[poise::command(rename = "公共自行車", slash_command)]
pub async fn bike(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "bike_availability",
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
#[poise::command(rename = "航班動態", slash_command)]
pub async fn flight(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "flight",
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
#[poise::command(rename = "交通事故", slash_command)]
pub async fn traffic_accident(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "traffic_accident",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "停車場", slash_command)]
pub async fn car_park(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "car_park", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "公車站牌", slash_command)]
pub async fn bus_stop(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "bus_stop", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "汽機車登記", slash_command)]
pub async fn vehicle_county(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "vehicle_county", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "交通違規取締", slash_command)]
pub async fn traffic_enforcement(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "traffic_enforcement",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = transport();
    command.description = Some("交通資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "freeway_traffic" => "查詢高速公路即時路況（路段旅行速率）",
                "rail_alert" => "查詢臺鐵與高鐵營運通阻",
                "train" => "查詢臺鐵列車即時位置與誤點",
                "bike" => "查詢公共自行車即時車位（YouBike）",
                "flight" => "查詢機場航班動態（全國各機場）",
                "traffic_accident" => "查詢A1 類道路交通事故",
                "car_park" => "查詢路外停車場與車位數",
                "bus_stop" => "查詢市區公車站牌",
                "vehicle_county" => "查詢汽機車登記數（各縣市每年）",
                "traffic_enforcement" => "查詢各縣市每月取締酒駕與交通違規舉發件數",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
