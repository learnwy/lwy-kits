//! Call-scoped independent approval DTOs, outside the wire schema.
use super::super::super::*;
use crate::semantic::{graph::*, target_types::*};
/// One call-scoped zero-argument non-value selection, supplied before preparation.
pub struct InternalHasherSupportSelectionV1<'a> {
    /// Full original declaration identity.
    pub declaration: &'a RenderSymbolId,
    /// Original request-local declaration origin.
    pub origin: OriginId,
    /// Exact argument issuer key.
    pub argument_issuer: &'a HelperKeyV1,
    /// Separately selected representation contract.
    pub representation_contract: &'a Revision,
}
/// Trusted composition input; never reconstructed from candidate metadata or bytes.
pub struct InternalHasherRepresentationApprovalV1<'a> {
    /// Independently mapped genuine declaration and origin.
    pub declaration: &'a DeclarationBindingV1,
    /// Independently selected complete issuer binding.
    pub argument_issuer: &'a TargetHelperBindingV1,
    /// Independently approved representation contract.
    pub representation_contract: &'a Revision,
}
/// External approval scoped to the original attempt and complete selected profile.
pub struct InternalHasherAdmissionContextV1<'a> {
    /// Original immutable input lineage.
    pub binding: &'a TargetRequestBindingV1,
    /// Complete independently selected profile identity.
    pub profile: &'a ProfileId,
    /// Finite independent approvals; duplicate identities reject.
    pub approved: &'a [InternalHasherRepresentationApprovalV1<'a>],
}
/// Borrowed early selection and its independently trusted authority.
pub struct InternalHasherSupportInputsV1<'a> {
    /// Nonempty finite requested relation.
    pub selected: &'a [InternalHasherSupportSelectionV1<'a>],
    /// Trusted expected relation, external to the candidate.
    pub admission: &'a InternalHasherAdmissionContextV1<'a>,
}
