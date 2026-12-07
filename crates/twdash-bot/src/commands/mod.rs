//! Every slash command, with its Chinese localizations applied in one pass.

pub mod categories;
pub mod general;
pub mod locale;
pub mod stations;

use crate::app::{Data, Error};

/// Every command: general commands first, then one per topic, then the docs.
pub fn all() -> Vec<poise::Command<Data, Error>> {
    let mut commands = vec![
        general::ping::ping(),
        general::info::info(),
        general::admin::refresh(),
    ];
    commands.extend(categories::all());
    commands.push(general::docs::command());
    locale::localize(&mut commands);
    commands
}

#[cfg(test)]
mod tests;
