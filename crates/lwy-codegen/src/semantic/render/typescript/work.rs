//! Both source and ordinary emission use the same bounded operations, never a work owner constructor.
use crate::semantic::{
    graph::Digest,
    render_control::*,
    request::TypeEmissionRequest,
    target_resource::{
        RangeRenderInputsV1, SourceTargetWorkV1, StructuralTargetWorkV1, closed_wire::Kernel,
    },
    validate::RenderRejected,
};
pub(super) trait EmissionWork<'r> {
    fn request(&self) -> &'r TypeEmissionRequest;
    fn unit(&mut self) -> Result<(), SourceTypeRenderErrorV1>;
    fn poll(&mut self) -> Result<(), SourceTypeRenderErrorV1>;
    fn admit_items(&mut self, count: u64) -> Result<(), SourceTypeRenderErrorV1>;
    fn compare_bytes(
        &mut self,
        left: &[u8],
        right: &[u8],
    ) -> Result<std::cmp::Ordering, SourceTypeRenderErrorV1>;
    fn buffer(&mut self, bytes: u64) -> Result<RenderBufferV1, SourceTypeRenderErrorV1>;
    fn append(
        &mut self,
        buffer: &mut RenderBufferV1,
        bytes: &[u8],
    ) -> Result<(), SourceTypeRenderErrorV1>;
    fn finish(&mut self, buffer: RenderBufferV1) -> Result<Vec<u8>, SourceTypeRenderErrorV1>;
    fn digest(&mut self, bytes: &[u8]) -> Result<Digest, SourceTypeRenderErrorV1>;
    fn range_inputs(&mut self) -> Result<Option<RangeRenderInputsV1<'r>>, SourceTypeRenderErrorV1>;
    fn with_wire<T, X>(
        &mut self,
        request: &TypeEmissionRequest,
        run: impl FnOnce(&mut Kernel<'_, '_>) -> Result<T, X>,
        rejected: impl FnOnce(X) -> RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1>;
    fn reject<T>(&mut self, error: RenderRejected) -> Result<T, SourceTypeRenderErrorV1>;
}
macro_rules! forward {
    () => {
        fn request(&self) -> &'r TypeEmissionRequest {
            Self::request(self)
        }
        fn unit(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
            Self::unit(self)
        }
        fn poll(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
            Self::poll(self)
        }
        fn admit_items(&mut self, count: u64) -> Result<(), SourceTypeRenderErrorV1> {
            Self::admit_items(self, count)
        }
        fn compare_bytes(
            &mut self,
            left: &[u8],
            right: &[u8],
        ) -> Result<std::cmp::Ordering, SourceTypeRenderErrorV1> {
            Self::compare_bytes(self, left, right)
        }
        fn buffer(&mut self, bytes: u64) -> Result<RenderBufferV1, SourceTypeRenderErrorV1> {
            Self::buffer(self, bytes)
        }
        fn append(
            &mut self,
            buffer: &mut RenderBufferV1,
            bytes: &[u8],
        ) -> Result<(), SourceTypeRenderErrorV1> {
            Self::append(self, buffer, bytes)
        }
        fn finish(&mut self, buffer: RenderBufferV1) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
            Self::finish(self, buffer)
        }
        fn digest(&mut self, bytes: &[u8]) -> Result<Digest, SourceTypeRenderErrorV1> {
            Self::digest(self, bytes)
        }
        fn range_inputs(
            &mut self,
        ) -> Result<Option<RangeRenderInputsV1<'r>>, SourceTypeRenderErrorV1> {
            Self::range_inputs(self)
        }
        fn with_wire<T, X>(
            &mut self,
            request: &TypeEmissionRequest,
            run: impl FnOnce(&mut Kernel<'_, '_>) -> Result<T, X>,
            rejected: impl FnOnce(X) -> RenderRejected,
        ) -> Result<T, SourceTypeRenderErrorV1> {
            Self::with_wire(self, request, run, rejected)
        }
    };
}
impl<'r, 'p> EmissionWork<'r> for SourceTargetWorkV1<'r, 'p> {
    forward!();
    fn reject<T>(&mut self, error: RenderRejected) -> Result<T, SourceTypeRenderErrorV1> {
        Self::reject(self, error)
    }
}
impl<'r, 'p> EmissionWork<'r> for StructuralTargetWorkV1<'_, 'r, 'p> {
    forward!();
    fn reject<T>(&mut self, error: RenderRejected) -> Result<T, SourceTypeRenderErrorV1> {
        let request = self.request();
        self.with_wire(request, |_| Err(error), |error| error)
    }
}
