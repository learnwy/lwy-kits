use std::num::NonZeroU64;
use std::time::{Duration, Instant};

use crate::{ResourceLimits, SupervisedError};

/// Mandatory controls for a supervised run, independent of the legacy [`crate::Limits`].
// The driver that reads these controls is macOS-only; the public builders remain available on
// every platform, so suppress the non-macOS "field is never read" lint for the stored values.
#[derive(Clone, Copy, Debug)]
pub struct Supervision {
    pub(crate) deadline: Instant,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) stdout_limit: usize,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) stderr_limit: usize,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) resources: ResourceLimits,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) group_rss: Option<GroupRssLimit>,
}

impl Supervision {
    /// Use the host's absolute monotonic deadline and independent captured-stream limits.
    /// A zero byte limit permits only an empty stream. Reuse the same deadline across runs.
    pub fn new(deadline: Instant, stdout_limit: usize, stderr_limit: usize) -> Self {
        Self {
            deadline,
            stdout_limit,
            stderr_limit,
            resources: ResourceLimits::new(),
            group_rss: None,
        }
    }

    /// Require every explicitly supplied OS resource limit before execution.
    #[must_use]
    pub fn with_resources(mut self, limits: ResourceLimits) -> Self {
        self.resources = limits;
        self
    }

    /// Require sampled RSS supervision of the owned process group.
    #[must_use]
    pub fn with_group_rss(mut self, limit: GroupRssLimit) -> Self {
        self.group_rss = Some(limit);
        self
    }
}

/// A sampled sum of resident bytes for members of the owned process group.
///
/// This is a kill threshold, not an allocation cap. Sampling is not atomic across members;
/// churn, scheduling and kernel calls can cause overshoot. The interval is a target, not a
/// real-time guarantee. Deliberately detached descendants require separate host containment.
#[derive(Clone, Copy, Debug)]
pub struct GroupRssLimit {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) max_bytes: u64,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) sample_interval: Duration,
}

impl GroupRssLimit {
    /// Require a positive threshold and sampling interval.
    pub fn new(max_bytes: NonZeroU64, sample_interval: Duration) -> Result<Self, SupervisedError> {
        if sample_interval.is_zero() {
            return Err(SupervisedError::InvalidOptions);
        }
        Ok(Self {
            max_bytes: max_bytes.get(),
            sample_interval,
        })
    }
}
