//! The Discord side of the bot: startup, events, slash commands and interactive cards.
//! Data comes from `twdash-core` and charts from `twdash-render`.

pub mod app;
pub mod cards;
pub mod commands;
pub mod events;
pub mod notify;
pub mod sample;
pub mod tasks;

pub use twdash_core::{config, logger};
