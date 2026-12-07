mod guild;
mod ready;

use poise::serenity_prelude as serenity;

use crate::bot::{Data, Error};

pub async fn event_handler(
    framework: poise::FrameworkContext<'_, Data, Error>,
    event: &serenity::FullEvent,
) -> Result<(), Error> {
    match event {
        serenity::FullEvent::Ready { data_about_bot, .. } => ready::handle(data_about_bot).await,
        serenity::FullEvent::GuildCreate { .. } | serenity::FullEvent::GuildDelete { .. } => {
            guild::handle(event).await;
        }
        serenity::FullEvent::InteractionCreate {
            interaction: serenity::Interaction::Component(component),
        } => {
            let http = &framework.serenity_context.http;
            if let Err(error) =
                crate::commands::datasets::handle_component(http, framework.user_data, component).await
            {
                crate::logger::error!(
                    "Component {} failed: {error}",
                    component.data.custom_id
                );
            }
        }
        _ => {}
    }

    Ok(())
}
