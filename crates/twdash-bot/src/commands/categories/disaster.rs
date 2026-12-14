use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "防災",
    slash_command,
    subcommands(
        "typhoon_track",
        "typhoon_warning",
        "weather_warning",
        "earthquake",
        "earthquake_local",
        "disaster_alert",
        "debris_alert",
        "flood_sensor",
        "work_closure",
        "shelter",
        "shelter_report",
        "fire_incident",
        "tsunami",
        "weather_advisory"
    )
)]
pub async fn disaster(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "颱風路徑", slash_command)]
pub async fn typhoon_track(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "typhoon_track", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "颱風警報", slash_command)]
pub async fn typhoon_warning(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "typhoon_warning", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "天氣警特報", slash_command)]
pub async fn weather_warning(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "weather_warning", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "顯著有感地震", slash_command)]
pub async fn earthquake(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "earthquake", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "小區域有感地震", slash_command)]
pub async fn earthquake_local(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "earthquake_local", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "防災示警", slash_command)]
pub async fn disaster_alert(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "disaster_alert", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "土石流警戒", slash_command)]
pub async fn debris_alert(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "debris_alert", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "淹水感測", slash_command)]
pub async fn flood_sensor(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "測站或觀測點代碼"] site: Option<String>,
    #[description = "顯示測站清單以查找代碼"] stations: Option<bool>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "flood_sensor",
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
#[poise::command(rename = "停班停課", slash_command)]
pub async fn work_closure(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "work_closure", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "避難收容處所", slash_command)]
pub async fn shelter(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "shelter", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "收容所開設通報", slash_command)]
pub async fn shelter_report(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "shelter_report", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "火災事件", slash_command)]
pub async fn fire_incident(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "fire_incident", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "海嘯", slash_command)]
pub async fn tsunami(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "tsunami", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "低溫高溫濃霧", slash_command)]
pub async fn weather_advisory(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "weather_advisory", Endpoint::Latest, None, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = disaster();
    command.description = Some("防災資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "typhoon_track" => "查詢颱風路徑（熱帶氣旋）",
                "typhoon_warning" => "查詢颱風警報",
                "weather_warning" => "查詢天氣警特報（各縣市）",
                "earthquake" => "查詢顯著有感地震報告",
                "earthquake_local" => "查詢小區域有感地震報告",
                "disaster_alert" => "查詢防災示警（土石流、淹水、道路封閉、水庫放流）",
                "debris_alert" => "查詢土石流及大規模崩塌警戒",
                "flood_sensor" => "查詢淹水感測器即時淹水深度",
                "work_closure" => "查詢天然災害停止上班及上課情形",
                "shelter" => "查詢避難收容處所與開設狀態",
                "shelter_report" => "查詢收容所開設通報（災害期間）",
                "fire_incident" => "查詢火災事件",
                "tsunami" => "查詢海嘯資訊",
                "weather_advisory" => "查詢低溫特報、高溫資訊與濃霧特報",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
