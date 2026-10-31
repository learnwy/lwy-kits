//! Explicit generated-profile siblings borrow the existing bound option objects.
use super::*;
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
