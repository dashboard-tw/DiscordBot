
use poise::serenity_prelude::{
    AutocompleteChoice,
    CreateAutocompleteResponse,
};
use tokio::sync::OnceCell;

use crate::bot::{Context, Error};
use crate::sample::codes::get_languages;

static LANGUAGES: OnceCell<Vec<String>> = OnceCell::const_new();

async fn load_languages() -> Result<&'static Vec<String>, Error> {
    LANGUAGES
        .get_or_try_init(|| async {
            get_languages().await
                .map_err(|err| {
                    tracing::error!("Failed to load languages: {err}");
                    err
                })
        })
        .await
}

async fn autocomplete_language(
    _ctx: Context<'_>,
    partial: &str,
) -> CreateAutocompleteResponse {
    let languages = match load_languages().await {
        Ok(languages) => languages,
        Err(_) => {
            return CreateAutocompleteResponse::new();
        }
    };

    let partial_lower = partial.to_lowercase();
    let choices: Vec<AutocompleteChoice> = languages
        .iter()
        .filter(|lang| {
            lang.to_lowercase().contains(&partial_lower)
        })
        .take(25)
        .map(|lang| {
            AutocompleteChoice::new(
                lang.clone(),
                lang.clone(),
            )
        })
        .collect();

    CreateAutocompleteResponse::new()
        .set_choices(choices)
}

#[poise::command(
    slash_command,
    subcommands("sample")
)]
pub async fn docs(
    _ctx: Context<'_>,
) -> Result<(), Error> {
    Ok(())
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

pub fn command() -> poise::Command<crate::bot::Data, Error> {
    let mut command = docs();
    command.description = Some("開發文檔".into());
    for subcommand in &mut command.subcommands {
        subcommand.description = Some(
            match subcommand.name.as_ref() {
                "sample" => "各語言範例程式",
                _ => "文檔資訊",
            }
            .into(),
        );
    }
    command
}
