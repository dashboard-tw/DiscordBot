use poise::serenity_prelude::{AutocompleteChoice, CreateAutocompleteResponse};

use crate::bot::{Context, Error};
use crate::sample::codes::get_languages;

#[poise::command(
    slash_command,
    subcommands("sample")
)]
pub async fn docs(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

pub(crate) async fn autocomplete_language(
    _ctx: Context<'_>,
    partial: &str,
) -> CreateAutocompleteResponse {
    let languages = get_languages().await.unwrap_or_default();
    let partial_lower = partial.to_lowercase();

    let choices: Vec<AutocompleteChoice> = languages
        .into_iter()
        .filter(|lang| lang.to_lowercase().contains(&partial_lower))
        .take(25)
        .map(|lang| AutocompleteChoice::new(lang.clone(), lang))
        .collect();

    CreateAutocompleteResponse::new().set_choices(choices)
}

#[poise::command(slash_command)]
pub async fn sample(
    ctx: Context<'_>,
    #[description = "程式語言"]
    #[autocomplete = "autocomplete_language"]
    language: String,
) -> Result<(), Error> {
    ctx.say(format!("Choose: {}", language)).await?;
    Ok(())
}
