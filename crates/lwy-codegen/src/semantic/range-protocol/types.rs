//! DTOs retain exact original request IDs and explicit trust admission.
use crate::semantic::{
    codec_plan::*, graph::*, request::*, symbol::*, validate::RenderValidationContext,
};
/// One approved concrete Range conversion/factory binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeProtocolBindingV1 {
    /// Concrete Range node.
    pub range: TypeId,
    /// Exactly one of eight integer nodes.
    pub integer: TypeId,
    /// Authenticated builtin identity with exactly that I argument.
    pub identity: ConcreteTypeIdentity,
    /// Private four-field support record.
    pub wire: TypeId,
    /// Distinct defining-module encoder.
    pub to_wire: RenderSymbolId,
    /// Distinct defining-module validating factory conversion.
    pub from_wire: RenderSymbolId,
    /// Exact FRONT-approved concrete pure encoder signature.
    pub to_wire_signature: DeclSignature,
    /// Exact FRONT-approved concrete pure decoder signature.
    pub from_wire_signature: DeclSignature,
    /// Exact accepted Range contract.
    pub contract: Revision,
    /// Positive owner-assigned factory revision.
    pub factory_revision: u64,
    /// Exact selected helper closure.
    pub helpers: Vec<HelperRequirement>,
}
/// One explicitly admitted integer builtin declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeIntegerDeclarationV1 {
    /// One of the eight fixed integer kinds.
    pub kind: ScalarKind,
    /// Exact authenticated source declaration.
    pub declaration: RenderSymbolId,
}
/// Trusted caller composition, separate from untrusted binding DTOs.
pub struct RangeValidationContextV1<'a> {
    /// Existing borrowed semantics/opaque admission.
    pub validation: &'a RenderValidationContext,
    /// Exact authenticated builtin Range declaration.
    pub range_declaration: &'a RenderSymbolId,
    /// Exactly eight authenticated integer builtin declarations.
    pub integer_declarations: &'a [RangeIntegerDeclarationV1],
    /// FRONT-approved exact signatures and private conversion/factory selections.
    pub approved_bindings: &'a [RangeProtocolBindingV1],
}
/// Closed additional Range operation roles; old SymbolRole remains unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RangeOperationRoleV1 {
    /// Constant-size semantic sequence equality.
    Equal,
    /// Internal collection hash contribution.
    HashContribution,
    /// Accepted bounded canonical component text.
    Debug,
    /// Acquisition of an explicitly selected codec bundle.
    CodecDerive,
    /// Selected portable conversion to semantic Json.
    CodecToJson,
    /// Selected portable conversion from semantic Json.
    CodecFromJson,
}
impl RangeOperationRoleV1 {
    /// Whether an exact selected portable codec identity is required.
    pub fn is_codec(self) -> bool {
        matches!(
            self,
            Self::CodecDerive | Self::CodecToJson | Self::CodecFromJson
        )
    }
}
/// One actually emitted Range operation and its dependencies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeOperationV1 {
    /// Closed operation role.
    pub role: RangeOperationRoleV1,
    /// Required exactly for codec roles.
    pub codec_identity: Option<CodecIdentity>,
    /// Actual returned declaration.
    pub target: EmittedSymbol,
    /// Exact helper closure.
    pub helper_requirements: Vec<HelperRequirement>,
}
/// One concrete Range's returned companion entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeTypeApiV1 {
    /// Original request TypeId.
    pub range: TypeId,
    /// Full exact concrete identity.
    pub identity: ConcreteTypeIdentity,
    /// Exact protocol content.
    pub protocol: Revision,
    /// Complete actual selected operations.
    pub operations: Vec<RangeOperationV1>,
}
/// The additive lwy.range.module.v1 companion, retaining request-local IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeModuleApiV1 {
    /// Exact finite concrete Range entries.
    pub ranges: Vec<RangeTypeApiV1>,
}
