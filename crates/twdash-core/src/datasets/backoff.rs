//! Waiting after upstream failures instead of retrying at once.

use std::{
    hash::{BuildHasher, Hash, RandomState},
    time::Duration,
};

/// First wait after a failed fetch; it doubles with each further failure up to `MAX_BACKOFF`.
pub(super) const BASE_BACKOFF: Duration = Duration::from_secs(10);
pub(super) const MAX_BACKOFF: Duration = Duration::from_secs(300);

pub(super) fn backoff(failures: u32) -> Duration {
    BASE_BACKOFF
        .saturating_mul(1 << failures.saturating_sub(1).min(8))
        .min(MAX_BACKOFF)
}

/// Spreads a wait over ±20% so queries that failed together do not retry in the same second.
pub(super) fn jitter(wait: Duration, seed: impl Hash) -> Duration {
    // A fresh `RandomState` has fresh keys, so this differs on every call.
    let unit = (RandomState::new().hash_one(seed) % 1001) as f64 / 1000.0;
    wait.mul_f64(0.8 + 0.4 * unit)
}
