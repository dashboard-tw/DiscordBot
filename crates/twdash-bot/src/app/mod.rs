//! Starting the bot and the state every command shares.

pub mod banner;
mod client;
pub mod links;

pub use client::run;
/// Errors from commands and events; data-layer errors convert into it with `?`.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

pub type Context<'a> = poise::Context<'a, Data, Error>;

#[derive(Default)]
pub struct Data {
    pub datasets: twdash_core::datasets::DatasetClient,
}
