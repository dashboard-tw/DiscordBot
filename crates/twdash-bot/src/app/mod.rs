//! Starting the bot and the state every command shares.

pub mod banner;
mod client;
pub mod links;

pub use client::run;

use crate::cards::{CachedChart, ChartKey};
use std::{sync::Arc, time::Duration};
use twdash_core::{cache::TtlCache, image::Image};

/// Errors from commands and events; data-layer errors convert into it with `?`.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

pub type Context<'a> = poise::Context<'a, Data, Error>;

pub struct Data {
    pub datasets: twdash_core::datasets::DatasetClient,
    /// Drawn charts, by query, chart choice and data version.
    pub charts: TtlCache<ChartKey, Arc<CachedChart>>,
    /// Downloaded dataset images (radar, satellite), by address.
    pub images: TtlCache<String, Arc<Image>>,
}

/// A chart stays valid while its data does; the lifetime only bounds memory use.
const CHART_TTL: Duration = Duration::from_secs(30 * 60);
/// Radar and satellite images change about every ten minutes.
const IMAGE_TTL: Duration = Duration::from_secs(5 * 60);
const CACHE_BYTES: usize = 32 * 1024 * 1024;

impl Default for Data {
    fn default() -> Self {
        Self {
            datasets: Default::default(),
            charts: TtlCache::new(CHART_TTL, CACHE_BYTES),
            images: TtlCache::new(IMAGE_TTL, CACHE_BYTES),
        }
    }
}
