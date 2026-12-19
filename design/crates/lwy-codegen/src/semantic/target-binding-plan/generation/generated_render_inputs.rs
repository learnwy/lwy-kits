//! Explicit generated-profile siblings borrow the existing bound option objects.
use super::super::*;
/// One actual top-level function emitted into the TypeScript Codec program artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecProgramFunctionRoleV1 {
    /// Fresh per-run factory.
    Run,
    /// Codec value constructor selection.
    Value,
    /// Encode entry selection.
    Encode,
    /// Decode entry selection.
    Decode,
    /// To-JSON entry selection.
    ToJson,
    /// From-JSON entry selection.
    FromJson,
    /// Schema entry selection.
    Schema,
    /// Identity/version entry selection.
    Identity,
}
/// Measured UTF-8 boundaries and actual exported symbol; no loaded-code authority.
#[derive(Debug)]
pub struct CodecProgramFunctionSpanV1 {
    /// Original Codec request position.
    pub request_index: u32,
    /// Exact function role.
    pub role: CodecProgramFunctionRoleV1,
    /// Export token actually emitted into the artifact.
    pub export: String,
    /// Inclusive UTF-8 byte boundary.
    pub start: u64,
    /// Exclusive UTF-8 byte boundary.
    pub end: u64,
    /// Origin of the selected source operation.
    pub origin: crate::semantic::graph::OriginId,
}
/// Preserve the independent expectation owner's failure separately from target control.
#[derive(Debug)]
pub enum SourceExpectationErrorV1<E> {
    /// Original target attempt failed or stopped.
    Target(crate::semantic::render_control::SourceTypeRenderErrorV1),
    /// The independently guarded expectation owner rejected or stopped.
    Expectation(E),
}
impl<E> From<crate::semantic::render_control::SourceTypeRenderErrorV1>
    for SourceExpectationErrorV1<E>
{
    fn from(error: crate::semantic::render_control::SourceTypeRenderErrorV1) -> Self {
        Self::Target(error)
    }
}
/// Structural generated rendering options; no emitted records are caller inputs.
pub struct TargetGeneratedBoundRenderOptionsV1<'a> {
    /// Original unchanged bound options.
    pub bound: &'a TargetBoundRenderOptionsV1<'a>,
    /// Independent pre-emission selections.
    pub body: &'a GeneratedBodyPreInputsV1<'a>,
}
/// Source generated options retain the exact original control-containing object.
pub struct SourceTargetGeneratedBoundRenderOptionsV1<'a> {
    /// Original unchanged source bound options.
    pub bound: &'a SourceTargetBoundRenderOptionsV1<'a>,
    /// Independent pre-emission selections.
    pub body: &'a GeneratedBodyPreInputsV1<'a>,
}
