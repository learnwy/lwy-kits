//! Trusted C composition inputs; no filesystem or implementation lookup.
use crate::semantic::{request::*, validate::*};
/// Closed installed public API families understood by this emitter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CHelperApi {
    /// Ordinary immutable values, ABI 1.
    Value,
    /// Collection constructors, Value ABI 1.
    Collections,
    /// Scalar-exact text, ABI 1.
    Text,
    /// Pointer-free Regex programs, payload/grammar revision 1.
    Regex,
    /// Raw byte leaves, revision 1.
    Bytes,
    /// Sealed Numeric/Value composition, frame ABI 1.
    NumericValue,
    /// Sealed ordinary Range values, independent payload ABI 1.
    NumericRange,
    /// Schema codec and exact numeric leaf transport, ABI 1.
    Codec,
    /// Affine runtime locators, ABI 2.
    Runtime,
}
/// Exact trusted installed declaration selected by the composition owner.
/// The caller attests that the declarations describe the selected public package;
/// downstream C compilation/linking remains required qualification evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CHelperBinding {
    /// Closed public API (never an arbitrary header or target snippet).
    pub api: CHelperApi,
    /// Complete selected declaration, including signature/revision/algorithm/data.
    pub contract: HelperContract,
}
/// Explicit C host inputs. No environment, installed-package scan or compiler invocation occurs.
pub struct CRenderOptions<'a> {
    /// Exact native build ABI, checked against helper and export declarations.
    pub abi: RenderAbiContract,
    /// Trusted installed declarations; request metadata must match exactly.
    pub helpers: Vec<CHelperBinding>,
    /// Exact module-owned validating newtype factory selections.
    pub factories: Vec<CFactoryBinding>,
    /// Host cancellation probe. Cancellation rejects without publishing artifacts.
    pub cancelled: &'a dyn Fn() -> bool,
}
/// Trusted concrete factory selection. Revision is assigned by its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CFactoryBinding {
    /// Full concrete nominal identity, including specialization.
    pub identity: crate::semantic::graph::ConcreteTypeIdentity,
    /// Exact authored conversion pair from the validated CodecPlan.
    pub conversion: NewtypeConversion,
    /// Positive exact registry revision; never inferred from wire version.
    pub revision: u64,
}
pub(super) fn failure(code: RenderRejectCode, issue: ValidationIssue) -> RenderRejected {
    crate::semantic::validate::reject(code, issue, None)
}
pub(super) fn mismatch(issue: ValidationIssue) -> RenderRejected {
    failure(RenderRejectCode::ContractMismatch, issue)
}
pub(super) fn missing() -> RenderRejected {
    failure(RenderRejectCode::MissingHelper, ValidationIssue::Helper)
}
impl CHelperApi {
    pub(super) fn entry(self) -> &'static str {
        match self {
            Self::Value => "lwy-app/value.h",
            Self::Collections => "lwy-app/collections.h",
            Self::Text => "lwy-app/text.h",
            Self::Regex => "lwy-app/regex.h",
            Self::Bytes => "lwy-app/bytes.h",
            Self::NumericValue => "lwy-numeric/value.h",
            Self::NumericRange => "lwy-numeric/range.h",
            Self::Codec => "lwy-app/codec.h",
            Self::Runtime => "lwy-app/runtime.h",
        }
    }
}
