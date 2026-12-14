use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "醫療",
    slash_command,
    subcommands(
        "medical_facility",
        "ltc_facility",
        "food_rejection",
        "dengue_daily",
        "nhi_visit",
        "er_crowding",
        "nhi_indicator",
        "imaging_device",
        "self_pay_item",
        "home_care",
        "drug_claim",
        "death_cause",
        "cancer_incidence",
        "cdc_weekly",
        "drug_recall",
        "ems_month"
    )
)]
pub async fn medical(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "醫事機構", slash_command)]
pub async fn medical_facility(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(
        ctx,
        "medical_facility",
        Endpoint::Latest,
        county,
        None,
        page,
    )
    .await
}
#[poise::command(rename = "長照據點", slash_command)]
pub async fn ltc_facility(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "ltc_facility", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "邊境不合格食品", slash_command)]
pub async fn food_rejection(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "food_rejection", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "登革熱", slash_command)]
pub async fn dengue_daily(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "dengue_daily", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "健保就診人次", slash_command)]
pub async fn nhi_visit(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "nhi_visit", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "急診壅塞", slash_command)]
pub async fn er_crowding(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "er_crowding", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "健保品質指標", slash_command)]
pub async fn nhi_indicator(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "nhi_indicator", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "影像設備", slash_command)]
pub async fn imaging_device(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "imaging_device", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "自付差額特材", slash_command)]
pub async fn self_pay_item(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "self_pay_item", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "居家醫療", slash_command)]
pub async fn home_care(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "home_care", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "藥品申報量", slash_command)]
pub async fn drug_claim(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "drug_claim", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "死因統計", slash_command)]
pub async fn death_cause(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "death_cause", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "癌症發生", slash_command)]
pub async fn cancer_incidence(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "cancer_incidence", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "法定傳染病", slash_command)]
pub async fn cdc_weekly(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "cdc_weekly", Endpoint::Latest, county, None, page).await
}
#[poise::command(rename = "回收藥品", slash_command)]
pub async fn drug_recall(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "drug_recall", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "緊急救護", slash_command)]
pub async fn ems_month(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "ems_month", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = medical();
    command.description = Some("醫療衛生資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "medical_facility" => "查詢健保特約醫事機構（醫院、診所、藥局）",
                "ltc_facility" => "查詢長照服務據點（ABC 據點）",
                "food_rejection" => "查詢邊境查驗不合格食品",
                "dengue_daily" => "查詢登革熱每日確定病例",
                "nhi_visit" => "查詢健保門急診與住院就診人次（類流感、腸病毒、新冠）",
                "er_crowding" => "查詢急診轉住院暫留急診超過 48 小時比率",
                "nhi_indicator" => "查詢健保醫療品質指標（急診轉入病房、安寧、抗生素、健檢普及率）",
                "imaging_device" => "查詢醫院電腦斷層（CT）與磁振造影（MRI）設備",
                "self_pay_item" => "查詢民眾自付差額特材收費情形",
                "home_care" => "查詢居家醫療整合照護計畫參與院所",
                "drug_claim" => "查詢健保藥品申報量（依藥品分類分組）",
                "death_cause" => "查詢死因統計（按縣市、138 分類）",
                "cancer_incidence" => "查詢癌症發生統計（縣市、性別、癌別）",
                "cdc_weekly" => {
                    "查詢法定傳染病每週確定病例（流感併發重症、腸病毒併發重症、結核病）"
                }
                "drug_recall" => "查詢回收藥品",
                "ems_month" => "查詢各縣市每月消防緊急救護服務",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
