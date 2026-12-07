//! Waiting after upstream failures instead of retrying at once.

use std::time::Duration;

/// First wait after a failed fetch; it doubles with each further failure up to `MAX_BACKOFF`.
pub(super) const BASE_BACKOFF: Duration = Duration::from_secs(10);
pub(super) const MAX_BACKOFF: Duration = Duration::from_secs(300);

pub(super) fn backoff(failures: u32) -> Duration {
    BASE_BACKOFF.saturating_mul(1 << failures.saturating_sub(1).min(8)).min(MAX_BACKOFF)
}
