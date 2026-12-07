use super::datasets::send_dataset;
use crate::bot::{Context, Error};
use crate::http::datasets::Endpoint;
#[poise::command(slash_command, subcommands("results", "referendum", "election_live"))]
pub async fn election(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}
#[poise::command(slash_command)]
pub async fn results(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "election", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn referendum(
    ctx: Context<'_>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "referendum", Endpoint::Latest, None, None, page).await
}
#[poise::command(slash_command)]
pub async fn election_live(
    ctx: Context<'_>,
    #[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    send_dataset(ctx, "election_live", Endpoint::Latest, county, None, page).await
}
pub fn command() -> poise::Command<crate::bot::Data, Error> {
    let mut command = election();
    command.description = Some("選舉資訊查詢".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.name.as_ref() {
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
