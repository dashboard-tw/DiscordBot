//! How long each dataset's answers stay fresh.

use std::time::Duration;

use super::query::Endpoint;

/// Lifetime for datasets whose catalog entry gives no update interval.
pub const DEFAULT_TTL: Duration = Duration::from_secs(600);
pub(super) const MIN_TTL: Duration = Duration::from_secs(120);
pub(super) const MAX_TTL: Duration = Duration::from_secs(6 * 3600);
/// Station lists change rarely, whatever the dataset's update interval.
pub(super) const SITES_TTL: Duration = Duration::from_secs(24 * 3600);

/// How long an answer stays fresh: a quarter of the dataset's update interval, so new
/// upstream data shows up soon after it lands, bounded to 2 minutes – 6 hours.
pub fn cache_ttl(dataset: &str, endpoint: Endpoint) -> Duration {
    if endpoint == Endpoint::Sites {
        return SITES_TTL;
    }
    crate::models::update_seconds(dataset).map_or(DEFAULT_TTL, |seconds| {
        Duration::from_secs(seconds / 4).clamp(MIN_TTL, MAX_TTL)
    })
}
