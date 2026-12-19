//! Closed original Codec source-to-public-runtime associations.
use super::super::*;
use crate::semantic::{
    codec_plan::CodecIdentity,
    graph::{CodecProfile, Ownership, ReturnOwnership, Revision, TypeId},
    range_protocol::RangeProtocolBindingV1,
    request::{ByteRange, DeclSignature, HelperRequirement, OriginTable, TypeEmissionRequest},
    symbol::{AliasSymbol, TypeSymbol},
    target_resource::HelperKeyV1,
    target_types::{
        BoundaryAbi, ConcreteTargetSignatureV1, FrameLayoutV1, NativePackageRef, ProfileId,
        TargetSymbol, TargetTypeApiV1, TargetTypeRefV1,
    },
};
mod descriptor;
mod associations;
mod read;
mod encode;
mod owner;
mod prepared;
pub(in crate::semantic) use associations::source_associations as validate_codec_source_associations;
pub(in crate::semantic) use descriptor::receipt_binding as validate_codec_receipt_binding;
pub(in crate::semantic) use descriptor::shape as validate_codec_runtime_descriptor;
pub(in crate::semantic::target_resource) use encode::encode_structure as encode_codec_structure;
pub(in crate::semantic::target_resource) use owner::CodecPayload;
pub use prepared::*;
/// Actual supported public function signatures; variants carry no arbitrary type text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecRuntimeSignatureV1 {
    /// Binder creates the current-run Codec family.
    Family,
    /// Select the concrete Boolean worker.
    BooleanPrimitive,
    /// Build the four typed Codec workers.
    Workers,
    /// Select one retained generated function through the family.
    CompiledEntry,
    /// Resolve an actual binding in its consuming scope.
    ScopeLeaf,
    /// Declare the forward Codec value owner.
    Declaration,
    /// Compose an actual host Result representation.
    HostResult,
    /// Build bounded native metadata representations.
    Support,
    /// Wrap one selected entry's boundary.
    SelectedBoundary,
    /// Wrap one explicit-receiver family boundary.
    DynamicBoundary,
}

impl CodecRuntimeSignatureV1 {
    /// Exact public function selected by this closed ABI signature.
    pub fn export_name(self) -> &'static str {
        match self {
            Self::Family => "bindCodecValueFamilyV1",
            Self::BooleanPrimitive => "bindBooleanCodecPrimitiveV1",
            Self::Workers => "bindCodecWorkersV1",
            Self::CompiledEntry => "selectCompiledCodecEntryV1",
            Self::ScopeLeaf => "useGeneratedLeafV1",
            Self::Declaration => "declareCodecValueV1",
            Self::HostResult => "bindCodecHostResultV1",
            Self::Support => "bindCodecSupportV1",
            Self::SelectedBoundary => "bindCodecSelectedBoundaryV1",
            Self::DynamicBoundary => "bindCodecDynamicBoundaryV1",
        }
    }
}

/// One exact public APP function and its selected contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRuntimeExportV1 {
    /// Exact imported package, entry and function symbol.
    pub target: TargetSymbol,
    /// Full independently selected implementation contract.
    pub revision: Revision,
    /// Exact language-module ABI and its matching contract.
    pub abi: BoundaryAbi,
    /// Closed complete generic signature and stage.
    pub signature: CodecRuntimeSignatureV1,
}

/// Seven distinct program roles; derive itself is never a runtime callable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecRuntimeRoleV1 {
    /// Materialize the selected Codec value.
    Value,
    /// Encode a source value.
    Encode,
    /// Decode bytes.
    Decode,
    /// Convert a source value to JSON.
    ToJson,
    /// Convert JSON to a source value.
    FromJson,
    /// Return a bounded schema snapshot.
    Schema,
    /// Return a bounded identity snapshot.
    Version,
}
// Remove once funded compact or versioned H-WIRE preserves Wire, clone, Work and cleanup.
/// Original source operation and declaration, distinct from its implementation export.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(clippy::large_enum_variant, reason = "Keep inline H-WIRE.")]
pub enum CodecSourceOperationV1 {
    /// Exact source H-WIRE operation and frozen declared signature.
    Helper {
        /// Contract, revision and source symbol.
        key: HelperKeyV1,
        /// Original frozen source signature.
        declaration: DeclSignature,
    },
    /// Exact selected value request and full original identity.
    Value {
        /// Original selected request index.
        request_index: u32,
        /// Original source value type.
        value: TypeId,
        /// Full selected Codec identity.
        identity: CodecIdentity,
    },
}

/// Closed construction paths for the first Codec ABI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecRepresentationOwnerV1 {
    /// Original run's value representation.
    Value,
    /// Original run's Bytes representation.
    Bytes,
    /// Original run's JSON representation.
    Json,
    /// Original run's registered Codec representation.
    Codec,
    /// Fixed-size encode limits owner.
    EncodeLimits,
    /// Fixed-size decode limits owner.
    DecodeLimits,
    /// Bounded result-only encode error owner.
    EncodeError,
    /// Bounded result-only decode error owner.
    DecodeError,
    /// Bounded result-only schema owner.
    Schema,
    /// Bounded result-only identity owner.
    Identity,
    /// Actual registered Result wrapper, composed from separate success and error owners.
    HostResult,
}

/// Whether a representation may enter a Store or only carry a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecRepresentationCapabilityV1 {
    /// Registered Store-backed value.
    Value,
    /// Owned argument and result without Store boxing.
    Owned,
    /// Scoped result snapshot without input or Store capability.
    Result,
}

/// Closed source/native conversion applied at a boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecConversionV1 {
    /// Existing matching registered value owner.
    RegisteredValue,
    /// Checked encode limits including both unsigned Index values.
    EncodeLimits,
    /// Checked decode limits including maximum number digits.
    DecodeLimits,
    /// Bounded ordered encode error and path.
    EncodeError,
    /// Bounded ordered decode error, path and optional offset.
    DecodeError,
    /// Bounded complete schema graph.
    Schema,
    /// Bounded full identity and profile.
    Identity,
    /// Exact native Result wrapper with separately selected arms.
    HostResult,
}

/// Concrete source position and its original ownership.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecRepresentationPositionV1 {
    /// Ordered input parameter.
    Argument {
        /// Zero-based source argument position.
        index: u32,
        /// Exact source type.
        source: TargetTypeRefV1,
        /// Exact source argument ownership.
        ownership: Ownership,
    },
    /// Concrete returned value.
    Return {
        /// Exact source result type.
        source: TargetTypeRefV1,
        /// Exact source result ownership.
        ownership: ReturnOwnership,
    },
    /// One explicitly typed nested arm of the returned Result.
    ResultArm {
        /// The selected success or failure arm.
        arm: CodecResultArmV1,
        /// Original source type for that arm.
        source: TargetTypeRefV1,
        /// Original source ownership for that arm.
        ownership: ReturnOwnership,
    },
}

/// Native Result arms are separate representation positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecResultArmV1 {
    /// Successful value.
    Success,
    /// Domain error.
    Failure,
}

/// One selected native representation and its explicit conversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRepresentationBindingV1 {
    /// Original graph or support position, including ownership.
    pub position: CodecRepresentationPositionV1,
    /// Full representation contract revision.
    pub revision: Revision,
    /// Closed current-run construction and conversion owner.
    pub owner: CodecRepresentationOwnerV1,
    /// Exact public capability, never a result-only Store cast.
    pub capability: CodecRepresentationCapabilityV1,
    /// Exact closed source/native boundary conversion.
    pub conversion: CodecConversionV1,
    /// Ordered real public constructors; empty for an independently supplied run owner.
    pub constructors: Vec<CodecRuntimeSignatureV1>,
}

/// The selected/static path and explicit-receiver dynamic path remain distinct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecImplementationRecipeV1 {
    /// Eliminate the source receiver only for this exact admitted request.
    SelectedEntry {
        /// Exact selected role.
        role: CodecRuntimeRoleV1,
        /// Original selected request index.
        request_index: u32,
        /// Complete selected identity.
        identity: CodecIdentity,
    },
    /// Preserve the source Codec receiver as an argument.
    DynamicFamily {
        /// Exact dynamic role.
        role: CodecRuntimeRoleV1,
    },
}

/// One original operation joined to its independent runtime implementation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecImplementationBindingV1 {
    /// Original frozen source requirement.
    pub source: CodecSourceOperationV1,
    /// Exact selected construction/resolution functions in execution order.
    pub exports: Vec<CodecRuntimeSignatureV1>,
    /// Closed static or dynamic receiver recipe.
    pub recipe: CodecImplementationRecipeV1,
    /// Concrete checked signature before target emission.
    pub signature: ConcreteTargetSignatureV1,
    /// Original value type and representation positions in order.
    pub value: TypeId,
    /// Exact closed profile substitution, including the dynamic receiver path.
    pub profile: CodecProfile,
    /// Every argument and result owner, in source order.
    pub representations: Vec<CodecRepresentationBindingV1>,
}

/// Independently selected immutable ABI input, with separately pinned built entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRuntimeAbiV1 {
    /// Descriptor schema major.
    pub schema_major: u32,
    /// Descriptor schema minor.
    pub schema_minor: u32,
    /// Exact source-owned ABI revision.
    pub revision: Revision,
    /// Exact separately captured build receipt revision; it is not an ABI source digest.
    pub receipt: Revision,
    /// Exact supported factory-link revision.
    pub factory_link: Revision,
    /// Original selected generated profile.
    pub profile: ProfileId,
    /// Exact locked public runtime entry.
    pub runtime: NativePackageRef,
    /// Exact locked public values entry.
    pub values: NativePackageRef,
    /// Exact locked public standard-library entry.
    pub standard: NativePackageRef,
    /// Finite exact function descriptors.
    pub exports: Vec<CodecRuntimeExportV1>,
    /// Exact representations admitted before generation.
    pub representations: Vec<CodecRepresentationBindingV1>,
    /// Independently selected original implementation associations.
    pub bindings: Vec<CodecImplementationBindingV1>,
}

/// One actual emitted symbol joined to its independently selected Codec implementation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRuntimeSymbolBindingV1 {
    /// Index into the resource's actual symbol-binding table.
    pub symbol: u32,
    /// Index into the original Codec runtime ABI binding table.
    pub binding: u32,
    /// Ordered actual selector and resolution call sites from the typed emitter.
    pub calls: Vec<CodecRuntimeCallSiteV1>,
}

/// A measured use of one exact selected public runtime export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRuntimeCallSiteV1 {
    /// The supported exact public signature selected by the original ABI.
    pub export: CodecRuntimeSignatureV1,
    /// Actual target-source artifact containing the emitted call.
    pub artifact: String,
    /// Measured UTF-8 bytes in that artifact, not a caller-created offset.
    pub span: ByteRange,
}

/// An actual emitted public runtime import, independently matched to the original ABI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRuntimeImportV1 {
    /// Exact selected exported function signature.
    pub export: CodecRuntimeSignatureV1,
    /// Actual target-source artifact containing the import.
    pub artifact: String,
    /// Measured UTF-8 import bytes in that artifact.
    pub span: ByteRange,
}

/// Minor-3 payload, kept distinct from the old direct-helper import table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRuntimeResourceV1 {
    /// Exact captured original runtime descriptor and associations.
    pub abi: CodecRuntimeAbiV1,
    /// Actual emitted symbol associations; every index is validated on admission.
    pub symbols: Vec<CodecRuntimeSymbolBindingV1>,
    /// Exact actual imports selected before emission.
    pub imports: Vec<CodecRuntimeImportV1>,
    /// Frozen compile-time source requirements, never executable imports.
    pub static_helpers: Vec<HelperKeyV1>,
}

/// Minor-3 resource extends the original flat closed record with Codec associations.
/// Decoding this DTO alone does not admit its source, artifacts, or runtime associations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetTypeResourceV3 {
    /// Must be `lwy.target-type-resource`.
    pub schema: String,
    /// Must be one.
    pub major: u32,
    /// Must be three; old readers reject this different closed record.
    pub minor: u32,
    /// Exact host-issued request/input agreement.
    pub binding: TargetRequestBindingV1,
    /// Complete original request.
    pub request: TypeEmissionRequest,
    /// Total declaration closure.
    pub declarations: Vec<DeclarationBindingV1>,
    /// Complete finite type closure.
    pub definitions: Vec<DefinitionV1>,
    /// Exact source-ID bijection.
    pub type_map: Vec<TypeMapEntryV1>,
    /// Exact type operation API.
    pub api: TargetTypeApiV1,
    /// Exact frame layouts.
    pub layouts: Vec<FrameLayoutV1>,
    /// Actual emitted type symbols.
    pub type_symbols: Vec<TypeSymbol>,
    /// Actual alias bindings.
    pub alias_symbols: Vec<AliasSymbol>,
    /// Exact operation associations.
    pub operation_links: Vec<OperationLinkV1>,
    /// Actual declaration spans.
    pub symbol_bindings: Vec<SymbolBindingV1>,
    /// Original direct helper imports.
    pub helper_imports: Vec<HelperImportV1>,
    /// Exact combined frozen helper closure.
    pub helper_requirements: Vec<HelperRequirement>,
    /// Complete exact per-root Codec projections.
    pub codec_projections: Vec<CodecProjectionV1>,
    /// Exact accepted Range bindings.
    pub range_bindings: Vec<RangeProtocolBindingV1>,
    /// Original Range companion path.
    pub range_companion: Option<String>,
    /// Every other artifact, excluding this resource.
    pub artifacts: Vec<ArtifactRefV1>,
    /// Complete generated provenance.
    pub origins: OriginTable,
    /// Separate Codec implementation and actual symbol associations.
    pub codec_runtime: CodecRuntimeResourceV1,
}
