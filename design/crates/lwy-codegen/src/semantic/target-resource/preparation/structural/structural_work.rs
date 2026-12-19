//! Narrow emission operations; the original work owner cannot be replaced through this port.
use super::super::super::{wire::closed_wire::Kernel, *};
use crate::semantic::{
    graph::Digest, render_control::*, request::TypeEmissionRequest, validate::RenderRejected,
};

/// Scoped operations on the original owner, without mutable ownership or a reset path.
pub(in crate::semantic) struct StructuralTargetWorkV1<'w, 'r, 'p> {
    owner: &'w mut SourceTargetWorkV1<'r, 'p>,
}
impl<'w, 'r, 'p> StructuralTargetWorkV1<'w, 'r, 'p> {
    pub(in crate::semantic::target_resource) fn new(
        owner: &'w mut SourceTargetWorkV1<'r, 'p>,
    ) -> Self {
        Self { owner }
    }
    /// Exact original borrowed request.
    pub(in crate::semantic) fn request(&self) -> &'r TypeEmissionRequest {
        self.owner.request()
    }
    /// Admit one original-owner work unit.
    pub(in crate::semantic) fn unit(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
        self.owner.unit()
    }
    /// Poll the original control and retain its first terminal state.
    pub(in crate::semantic) fn poll(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
        self.owner.poll()
    }
    /// Observe cumulative expenditure without resetting it.
    pub(in crate::semantic) fn performed(&self) -> u64 {
        self.owner.performed()
    }
    /// Only lower the original total ceiling.
    pub(in crate::semantic) fn tighten_steps(
        &mut self,
        steps: u64,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.owner.tighten_steps(steps)
    }
    /// Bound a reservation using the remaining original allowance.
    pub(in crate::semantic) fn admit_items(
        &mut self,
        items: u64,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.owner.admit_items(items)
    }
    /// Compare actual bytes under the original meter.
    pub(in crate::semantic) fn compare_bytes(
        &mut self,
        left: &[u8],
        right: &[u8],
    ) -> Result<std::cmp::Ordering, SourceTypeRenderErrorV1> {
        self.owner.compare_bytes(left, right)
    }
    /// Reserve an output buffer under the original artifact limit.
    pub(in crate::semantic) fn buffer(
        &mut self,
        bytes: u64,
    ) -> Result<RenderBufferV1, SourceTypeRenderErrorV1> {
        self.owner.buffer(bytes)
    }
    /// Append actual emitted bytes under the same allowance.
    pub(in crate::semantic) fn append(
        &mut self,
        buffer: &mut RenderBufferV1,
        bytes: &[u8],
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.owner.append(buffer, bytes)
    }
    /// Finish bytes after the original final poll.
    pub(in crate::semantic) fn finish(
        &mut self,
        buffer: RenderBufferV1,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        self.owner.finish(buffer)
    }
    /// Hash actual bytes under the original meter.
    pub(in crate::semantic) fn digest(
        &mut self,
        bytes: &[u8],
    ) -> Result<Digest, SourceTypeRenderErrorV1> {
        self.owner.digest(bytes)
    }
    /// Borrow the genuine Range attachment without importing its work again.
    pub(in crate::semantic) fn range_inputs(
        &mut self,
    ) -> Result<Option<RangeRenderInputsV1<'r>>, SourceTypeRenderErrorV1> {
        self.owner.range_inputs()
    }
    /// Run a metered semantic stage, retaining the existing Kernel contract.
    pub(in crate::semantic) fn with_wire<T, X>(
        &mut self,
        request: &TypeEmissionRequest,
        run: impl FnOnce(&mut Kernel<'_, '_>) -> Result<T, X>,
        rejected: impl FnOnce(X) -> RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        self.owner.with_wire(request, run, rejected)
    }
}
