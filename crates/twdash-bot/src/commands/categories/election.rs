use crate::app::{Context, Data, Error};
use crate::cards::send_dataset;
use twdash_core::datasets::Endpoint;
#[poise::command(
    rename = "選舉",
    slash_command,
    subcommands("results", "referendum", "election_live")
)]
pub async fn election(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(rename = "選舉結果", slash_command)]
pub async fn results(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "election", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "公民投票", slash_command)]
pub async fn referendum(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "referendum", Endpoint::Latest, None, None, page).await
}
#[poise::command(rename = "即時開票", slash_command)]
pub async fn election_live(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "election_live", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<Data, Error> {
    let mut command = election();
    command.description = Some("選舉資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.identifying_name.as_ref() {
                "results" => "查詢選舉結果（總統、立委、縣市長、縣市議員）",
                "referendum" => "查詢全國性公民投票結果",
                "election_live" => "查詢選舉日即時開票（縣市長）",
                _ => "資訊查詢",
            }
            .into(),
        );
    }
    command
}
