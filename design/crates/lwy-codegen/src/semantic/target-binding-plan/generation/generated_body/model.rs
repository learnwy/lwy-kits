//! Borrowed closed identities reuse the canonical owners without a new wire format.
use super::super::super::*;
use crate::semantic::codec_plan::CodecIdentity;
use crate::semantic::{graph::*, request::*, symbol::*, target_types::*};

/// Exact existing operation identity, borrowed without cloning recursive keys.
#[derive(Clone, Copy)]
pub enum GeneratedBodyEntryV1<'a> {
    /// One canonical binding-plan role.
    Binding {
        /// Exact canonical catalogue leaf.
        leaf: &'a str,
        /// Full existing canonical identity.
        key: &'a ConcreteBindingKeyV1,
        /// Exact Call or framed entry role.
        role: BindingRoleKindV1,
    },
    /// One existing request-local API operation.
    TypeOperation {
        /// Original graph type identity.
        type_id: TypeId,
        /// Existing operation role.
        role: ValueOperationRoleV1,
        /// Existing optional member identity.
        member: Option<&'a str>,
    },
    /// A codec operation keyed by its original complete request identity.
    CodecOperation {
        /// Original codec root graph type.
        type_id: TypeId,
        /// Identity-bearing codec role.
        role: ValueOperationRoleV1,
        /// Full independently selected codec identity.
        identity: &'a CodecIdentity,
    },
}

/// The original typed compiler signature, not generated source text.
#[derive(Clone, Copy)]
pub enum GeneratedBodySignatureV1<'a> {
    /// Exact binding Call/Begin/Resume/Cancel/Ack signature.
    Binding(&'a BindingEntrySignatureV1),
    /// Exact existing type-operation signature.
    TypeOperation(&'a ConcreteTargetSignatureV1),
}

/// One exact typed representation position; controls remain their own typed values.
#[derive(Clone, Copy)]
pub enum GeneratedBodyValueV1<'a> {
    /// Binding argument, including existing typed control arguments.
    BindingParameter(&'a BindingParameterV1),
    /// Binding return, including existing typed control results.
    BindingReturn(&'a BindingReturnV1),
    /// Ordinary type-operation argument.
    TypeParameter(&'a TargetParameterV1),
    /// Ordinary type-operation return and ownership.
    TypeReturn {
        /// Actual result reference.
        r#type: &'a TargetTypeRefV1,
        /// Exact original ownership.
        ownership: ReturnOwnership,
    },
}

/// Explicit profile behavior; names and labels never infer executable capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratedBodyProfileModeV1 {
    /// Existing structural result with no body claims.
    Structural,
    /// Complete factory/body associations are mandatory before publication.
    ExecutableFactory,
}

/// Selected additive profile capability; this metadata is not runtime membership.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedFactoryLinkCapabilityV1 {
    /// Actual selected factory-link contract revision from its owner.
    pub contract: Revision,
}

/// Independent selected profile facts, supplied by the profile/distribution owner.
#[derive(Clone, Copy)]
pub struct GeneratedBodyProfileV1<'a> {
    /// Actual original selected package profile.
    pub profile: &'a ProfileId,
    /// Actual selected body-link contract revision; no version is invented here.
    pub contract: &'a Revision,
    /// Explicit structural or executable result requirements.
    pub mode: GeneratedBodyProfileModeV1,
    /// Required real selected capability for an executable profile.
    pub factory_link: Option<&'a GeneratedFactoryLinkCapabilityV1>,
}

/// Distinct declaration purposes; a body cannot masquerade as a factory export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratedBodyDeclarationKindV1 {
    /// Actual public factory export.
    FactoryExport,
    /// Actual concrete emitted implementation declaration.
    Implementation,
}

/// Actual typed emission association to retained ordinary source bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedBodyDeclarationV1 {
    /// Actual callable package/module/name/category.
    pub target: TargetSymbol,
    /// Actual artifact and declaration namespace from target emission IR.
    pub emitted: EmittedSymbol,
    /// Exact half-open UTF-8 declaration span.
    pub span: ByteRange,
    /// Actual request-local provenance.
    pub origin: OriginId,
    /// Actual emitted declaration visibility.
    pub visibility: TargetVisibilityV1,
    /// Factory export or implementation, never an inferred alias.
    pub kind: GeneratedBodyDeclarationKindV1,
}
