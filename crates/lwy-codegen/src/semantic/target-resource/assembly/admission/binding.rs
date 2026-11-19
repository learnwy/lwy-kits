//! Host-issued request instances; hashes never replace source authority.
use super::super::super::{ArtifactRefV1, SourceTargetWorkV1, kernel::Kernel};
use crate::semantic::{
    graph::Revision, render_control::SourceTypeRenderErrorV1, request::RenderLimits,
};
/// One host-issued request instance in an explicit issuer domain.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RequestInstanceV1 {
    /// Nonempty ASCII issuer identifier.
    pub authority: String,
    /// Exactly 32 lowercase hexadecimal digits, unique within this issuer.
    pub instance: String,
    /// Non-reused revision selected by that issuer.
    pub generation: u64,
}
/// An admitted input's provenance class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TargetInputKindV1 {
    /// Source revision.
    Source,
    /// Library revision.
    Library,
    /// Profile revision.
    Profile,
    /// ABI revision.
    Abi,
    /// Helper revision.
    Helper,
    /// Options revision.
    Options,
    /// Separately captured Codec runtime artifact receipt, valid only in resource minor 3.
    CodecRuntimeReceipt,
}
/// Exact original input identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TargetInputRevisionV1 {
    /// Input class.
    pub kind: TargetInputKindV1,
    /// Issuer-scoped input key.
    pub key: String,
    /// Exact input revision.
    pub revision: Revision,
}
/// Immutable agreement with the caller's current generation or trusted package.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TargetRequestBindingV1 {
    /// Exact request instance.
    pub request: RequestInstanceV1,
    /// Exact compiler build/API epoch.
    pub compiler: Revision,
    /// DESIGN contract revision.
    pub design_contract: Revision,
    /// Projection contract revision.
    pub projection_contract: Revision,
    /// Exact language semantics.
    pub semantics: Revision,
    /// Exact profile revision.
    pub profile: Revision,
    /// All exact admitted original inputs, sorted by canonical (kind,key).
    pub inputs: Vec<TargetInputRevisionV1>,
}
impl TargetRequestBindingV1 {
    /// Order the owned input rows exactly as the resource encoder does.
    /// The existing Work pays for sorting and rejecting duplicate input keys.
    pub fn into_canonical_with_work_v1(
        mut self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        owner.with_wire(
            owner.request(),
            |k| {
                self.sort_input_rows(k)?;
                for pair in self.inputs.windows(2) {
                    k.unit()?;
                    distinct_input_key(&pair[0], &pair[1], k)?;
                }
                Ok(self)
            },
            super::source::mapped,
        )
    }

    pub(in crate::semantic::target_resource) fn sort_input_rows(
        &mut self,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), TargetResourceReadErrorV1> {
        k.sort(&mut self.inputs, |input| input)
    }
}

pub(in crate::semantic::target_resource) fn distinct_input_key(
    previous: &TargetInputRevisionV1,
    input: &TargetInputRevisionV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), TargetResourceReadErrorV1> {
    // The canonical Wire record puts kind and key before revision.
    if previous.kind == input.kind
        && k.compare_bytes(previous.key.as_bytes(), input.key.as_bytes())?
            .is_eq()
    {
        return Err(TargetResourceReadErrorV1::DuplicateKey);
    }
    Ok(())
}

/// Caller-trusted metadata obtained outside the bytes being admitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetResourceAdmissionV1 {
    /// Exact expected request/generation binding.
    pub expected_binding: TargetRequestBindingV1,
    /// Trusted resource artifact identity, excluding self-authentication.
    pub resource: ArtifactRefV1,
    /// Tight independent reader budgets.
    pub limits: RenderLimits,
}
/// Explicit finite bundle; implementations must not fall back to I/O/discovery.
pub trait TargetArtifactBytesV1 {
    /// Borrow the named supplied artifact bytes.
    fn get(&self, path: &str) -> Option<&[u8]>;
}
/// Precise resource admission failure, separate from frozen render rejection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetResourceReadErrorV1 {
    /// Malformed, noncanonical or unsupported closed wire schema.
    Encoding,
    /// An independent resource budget is exhausted.
    Limit,
    /// Supplied bytes disagree with trusted integrity metadata.
    Integrity,
    /// Exact expected request/input identity differs.
    RequestMismatch,
    /// Existing type/declaration is structurally invalid.
    GraphInvalid,
    /// A referenced admitted graph/support/declaration/map key is absent.
    MissingReference,
    /// A keyed table repeats an identity.
    DuplicateKey,
    /// Otherwise-valid source/definition/schema association differs.
    ProjectionMismatch,
    /// Returned symbol or span association differs.
    SymbolMismatch,
    /// Helper declaration/import/revision/closure differs.
    HelperMismatch,
    /// Accepted Range binding/companion/projection differs.
    RangeMismatch,
}
impl std::fmt::Display for TargetResourceReadErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "target resource rejected: {self:?}")
    }
}
impl std::error::Error for TargetResourceReadErrorV1 {}
