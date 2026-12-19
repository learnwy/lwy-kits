//! Retain the original meter's first observed resource limit.
use super::Kernel;
use crate::semantic::render_control::{ResourceLimitBound, ResourceLimitStage};

type LimitCapture = (Option<ResourceLimitStage>, Option<ResourceLimitBound>, u64);

impl Kernel<'_, '_> {
    pub(in crate::semantic) fn begin_limit_capture(&mut self, stage: &'static str) {
        self.work.begin_resource_limits(stage);
    }
    pub(in crate::semantic) fn limit_stage(&mut self, stage: &'static str) {
        self.work.resource_stage(stage);
    }
    pub(in crate::semantic) fn note_limit(
        &mut self,
        dimension: &'static str,
        required: u64,
        available: u64,
    ) {
        self.work
            .note_resource_bound(dimension, required, available);
    }
    pub(in crate::semantic) fn take_limit_capture(&mut self) -> LimitCapture {
        let (stage, bound) = self.work.take_resource_limit();
        (stage, bound, self.work.remaining())
    }
}
