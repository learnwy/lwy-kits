use std::num::NonZeroU64;

use crate::SupervisedError;

/// Optional mandatory resource requests. An omitted resource keeps its inherited limit.
// These values are read only by the macOS-gated preparation driver; the builders are public on
// every platform.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResourceLimits {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) cpu: Option<CpuLimit>,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) open_files: Option<DescriptorLimit>,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) core_dump: Option<CoreDumpLimit>,
}

impl ResourceLimits {
    /// Start with no resource-limit changes.
    pub fn new() -> Self {
        Self::default()
    }

    /// Require the per-process inherited CPU limit.
    #[must_use]
    pub fn with_cpu(mut self, limit: CpuLimit) -> Self {
        self.cpu = Some(limit);
        self
    }

    /// Require the per-process soft and hard open-descriptor limit.
    #[must_use]
    pub fn with_open_files(mut self, limit: DescriptorLimit) -> Self {
        self.open_files = Some(limit);
        self
    }

    /// Require the per-process soft and hard core-file size limit.
    #[must_use]
    pub fn with_core_dump(mut self, limit: CoreDumpLimit) -> Self {
        self.core_dump = Some(limit);
        self
    }
}

/// Per-process CPU seconds, inherited by descendants; not a process-group CPU budget.
#[derive(Clone, Copy, Debug)]
pub struct CpuLimit {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) soft: u64,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) hard: u64,
}

impl CpuLimit {
    /// Require soft and hard limits in whole seconds; soft must not exceed hard.
    pub fn seconds(soft: NonZeroU64, hard: NonZeroU64) -> Result<Self, SupervisedError> {
        if soft > hard {
            return Err(SupervisedError::InvalidOptions);
        }
        Ok(Self {
            soft: soft.get(),
            hard: hard.get(),
        })
    }
}

/// Per-process soft and hard limit on open file descriptors.
#[derive(Clone, Copy, Debug)]
pub struct DescriptorLimit(#[cfg_attr(not(target_os = "macos"), allow(dead_code))] pub(crate) u64);

impl DescriptorLimit {
    /// Require this finite descriptor limit. Values the platform cannot apply are refused.
    pub fn new(max_open_files: NonZeroU64) -> Self {
        Self(max_open_files.get())
    }
}

/// Per-process soft and hard core-file size limit in bytes.
#[derive(Clone, Copy, Debug)]
pub struct CoreDumpLimit(#[cfg_attr(not(target_os = "macos"), allow(dead_code))] pub(crate) u64);

impl CoreDumpLimit {
    /// Disable core-file generation.
    pub const DISABLED: Self = Self(0);

    /// Require this finite maximum core-file size in bytes.
    pub fn bytes(max_bytes: u64) -> Self {
        Self(max_bytes)
    }
}
