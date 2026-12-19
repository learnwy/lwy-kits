//! Borrowed producer inputs are metadata, not source or executable capabilities.
use super::super::*;
use crate::semantic::{
    graph::*, request::*, symbol::EmittedSymbol, target_resource::*, target_types::*,
};
/// Ordered formal kind at a declaration or nominal constructor boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingArgumentKindV1 {
    /// A type argument.
    Type,
    /// A length argument.
    Length,
    /// A codec-profile argument.
    CodecProfile,
}
/// Checked normalization facts supplied by the declaration owner.
pub struct BindingDeclarationInputV1<'a> {
    /// Exact real declaration.
    pub declaration: &'a RenderSymbolId,
    /// Full formal argument-kind order, including finite numeric expansion args.
    pub formal_order: &'a [BindingArgumentKindV1],
    /// Type binder index to full-argument position.
    pub type_arguments: &'a [u32],
    /// Const binder index to full-argument position.
    pub length_arguments: &'a [u32],
    /// Profile binder index to full-argument position.
    pub profile_arguments: &'a [u32],
    /// Checked Self substitution where an impl owns it.
    /// Checked finite intrinsic effects, only for the accepted AS/all/race/deadline rule.
    pub intrinsic_effects: Option<&'a [OperationRef]>,
    /// Checked Self substitution where an impl owns it.
    pub self_type: Option<&'a DeclType>,
}
/// Admitted logical type to request/resource type association.
pub struct BindingTypeInputV1<'a> {
    /// Concrete alias-normalized logical source type.
    pub source: &'a DeclType,
    /// Exact request/resource reference.
    pub target: &'a TargetTypeRefV1,
}
/// Actual scalar source declaration; checked by FRONT against its admitted bundle.
pub struct BindingScalarInputV1<'a> {
    /// Existing semantic scalar kind.
    pub kind: ScalarKind,
    /// Exact actual declaration.
    pub declaration: &'a RenderSymbolId,
}
/// Qualified operation summary; it does not introduce source effects.
pub struct BindingOperationInputV1<'a> {
    /// Canonical leaf.
    pub leaf: &'a str,
    /// Actual complete concrete key produced by common planning.
    pub key: &'a ConcreteBindingKeyV1,
    /// Exact normalized checked signature, retaining source parameter names.
    pub signature: &'a DeclSignature,
    /// Checked source visibility.
    pub visibility: TargetVisibilityV1,
    /// Actual projected source arguments.
    pub parameters: &'a [TargetParameterV1],
    /// Actual projected source result.
    pub result: &'a TargetTypeRefV1,
    /// Complete checked frame/channel/type association, absent for leaf.
    pub control: Option<&'a BindingControlPlanV1>,
    /// Complete concrete source/derive/codec/callback/cleanup/service requirements.
    pub requirements: &'a [HelperRequirement],
    /// Qualified implementation can retain recovery, suspend, dispatch or transfer affine state.
    pub runtime_required: bool,
    /// A callable exists anywhere in a parameter or private conversion channel.
    pub accepts_callable: bool,
}
/// Actual artifact declaration for a returned callable or control type.
pub struct BindingArtifactInputV1<'a> {
    /// Actual returned package.
    pub package: &'a NativePackageRef,
    /// Exact externally supplied typed declaration corresponding to the indexed bytes.
    pub declaration: BindingArtifactDeclarationV1<'a>,
    /// Actual emitted declaration and resource span association.
    pub symbol: &'a EmittedSymbol,
    /// Inclusive declaration byte boundary in the actual indexed artifact.
    pub declaration_start: u64,
    /// Exclusive declaration byte boundary.
    pub declaration_end: u64,
    /// Actual declaration provenance.
    pub origin: OriginId,
}
/// Actual syntax helper body and independently selected implementation inputs.
pub struct BindingFiniteHelperInputV1<'a> {
    /// Actual body bytes are encoded and compared to this complete body.
    pub body: &'a FiniteHelperBodyV1,
    /// Confined ordinary artifact path chosen by the package owner.
    pub path: &'a str,
    /// Actual pre-emission interface/package selection.
    pub package: &'a NativePackageRef,
    /// Real independently selected implementation dependency roots.
    pub dependencies: &'a [HelperRequirement],
}
/// Independently supplied admission/projection context; equality is not authority.
#[derive(Clone, Copy)]
pub struct TargetBindingInputsV1<'a> {
    /// Exact accepted target-binding revision from outside the product.
    pub contract: &'a Revision,
    /// Exact originating request/input binding.
    pub binding: &'a TargetRequestBindingV1,
    /// Independently admitted library source identity.
    pub library: &'a PackageInstanceId,
    /// Independently admitted strict bundle content.
    pub bundle_content: &'a Digest,
    /// Original complete builtin metadata, retaining absent signatures and categories.
    pub builtins: &'a [BindingBuiltinInputV1<'a>],
    /// Exact actual builtin constructor declarations for source-shape projection.
    pub constructors: &'a [BindingConstructorInputV1<'a>],
    /// Actual admitted native protocol resources and member definitions.
    pub native_events: &'a [BindingNativeEventInputV1<'a>],
    /// Full actual catalogue classifications from the producer.
    pub index: &'a [LeafDispositionV1],
    /// Complete canonical leaf set from the first authoritative catalogue.
    pub catalogue_leaves: &'a [String],
    /// Complete canonical leaf set from the second authoritative catalogue.
    pub grammar_leaves: &'a [String],
    /// Actual source-resource path/digest closure.
    pub resources: &'a [SourceResourceRefV1],
    /// Complete selected concrete operations, independently supplied by LOWER.
    pub operations: &'a [BindingOperationInputV1<'a>],
    /// Admitted source template argument projection.
    pub declarations: &'a [BindingDeclarationInputV1<'a>],
    /// Actual concrete logical/source target type map.
    pub types: &'a [BindingTypeInputV1<'a>],
    /// Actual scalar source identities.
    pub scalars: &'a [BindingScalarInputV1<'a>],
    /// Actual Array source constructor declaration.
    pub array: &'a RenderSymbolId,
    /// Actual Result source declaration.
    pub result: &'a RenderSymbolId,
    /// Actual SizeError source declaration.
    pub size_error: &'a RenderSymbolId,
    /// Actual independently selected target/profile name and path ceilings.
    pub name_limits: BindingNameLimitsV1,
    /// Exact selected package/profile/module/dependency limits.
    pub package: &'a TargetPackagePlanV1,
    /// Complete actual helper contracts, including projected syntax helpers.
    pub helpers: &'a [HelperContract],
    /// Complete actual finite syntax helper bodies.
    pub finite_helpers: &'a [BindingFiniteHelperInputV1<'a>],
    /// Matching independently admitted resource; no source proof is recovered.
    pub resource: &'a ResolvedTargetTypeResourceV1,
    /// Independently trusted identity of the matching admitted type resource.
    pub resource_artifact: &'a ArtifactRefV1,
    /// Finite supplied artifact bytes, without I/O fallback.
    pub artifacts: &'a dyn TargetArtifactBytesV1,
    /// Actual returned callable/control declaration associations.
    pub declarations_in_artifacts: &'a [BindingArtifactInputV1<'a>],
    /// Complete target/profile transformed namespace occupied by foreign exports.
    pub occupied: &'a [BindingOccupiedNameV1],
}
/// A fully transformed target namespace token plus its real source origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingOccupiedNameV1 {
    /// Exact selected package.
    pub package: NativePackageRef,
    /// Actual transformed target module/path tokens.
    pub module: Vec<String>,
    /// Actual transformed exported token.
    pub name: String,
    /// Real conflicting source origin.
    pub origin: OriginId,
}
/// Tight independently selected fresh-reader admission.
pub struct TargetBindingAdmissionV1<'a> {
    /// Exact externally trusted plan artifact identity.
    pub artifact: &'a ArtifactRefV1,
    /// Tight independent limits, never taken from the product.
    pub limits: &'a RenderLimits,
    /// Complete external metadata and finite resource/artifact associations.
    pub inputs: &'a TargetBindingInputsV1<'a>,
}

/// Original catalogue category; a signature never proves source callability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingBuiltinCategoryV1 {
    /// Type identity.
    Type,
    /// Constraint identity.
    Constraint,
    /// Schema identity.
    Schema,
    /// Syntax identity.
    Syntax,
    /// Boundary identity.
    Boundary,
    /// Actual source constructor.
    Constructor,
    /// Actual source function/method.
    Function,
    /// Authenticated intrinsic rule/declaration.
    Intrinsic,
}
/// Actual original builtin metadata selected from the admitted bundle.
#[derive(Clone, Copy)]
pub struct BindingBuiltinInputV1<'a> {
    /// Exact canonical leaf.
    pub leaf: &'a str,
    /// Actual original source reference.
    pub source: &'a BuiltinSourceRef,
    /// Original category.
    pub category: BindingBuiltinCategoryV1,
    /// Original static-only classification.
    pub static_only: bool,
    /// Original optional source signature.
    pub signature: Option<&'a DeclSignature>,
    /// Exact original semantics.
    pub semantics: &'a Revision,
    /// Original unmodified helper requirements.
    pub requirements: &'a [HelperRequirement],
}
/// Builtin structural constructor roles; no new semantic TypeShape is introduced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingConstructorKindV1 {
    /// Fixed Array.
    Array,
    /// List.
    List,
    /// Map.
    Map,
    /// Set.
    Set,
    /// Option.
    Option,
    /// Nullable.
    Nullable,
    /// Presence.
    Presence,
    /// Result.
    Result,
    /// Outcome.
    Outcome,
    /// Range.
    Range,
    /// Task.
    Task,
    /// Resource.
    Resource,
    /// Stream.
    Stream,
    /// Codec.
    Codec,
    /// Scope/Grant/Borrow token.
    RuntimeToken(RuntimeTokenKind),
}
/// Real builtin declaration association supplied by the admitted declaration owner.
pub struct BindingConstructorInputV1<'a> {
    /// Exact source declaration, including source package content.
    pub declaration: &'a RenderSymbolId,
    /// Its actual existing semantic constructor role.
    pub kind: BindingConstructorKindV1,
}
/// Typed emitted declaration facts supplied by the real target emitter/build owner.
pub enum BindingArtifactDeclarationV1<'a> {
    /// Exact concrete adapter declaration.
    Role(&'a BindingRoleV1),
    /// Operation-indexed control family and its full checked definition basis.
    Control {
        /// Full enclosing semantic key.
        key: &'a ConcreteBindingKeyV1,
        /// Exact returned type role.
        role: ControlTypeRoleV1,
        /// Complete checked channels and type associations used by the definition.
        plan: &'a BindingControlPlanV1,
    },
}
/// Resolved native member facts retain their owner's complete typed protocol resource.
/// The supplying owner authenticates and parses that protocol; this module verifies the join.
pub struct BindingNativeEventInputV1<'a> {
    /// Exact closed NativeEvent association from the selected protocol owner.
    pub event: &'a BindingChannelPayloadV1,
    /// Complete real protocol resource in the finite supplied artifact bundle.
    pub resource: &'a ArtifactRefV1,
    /// Exact declared completion/disposal member names from that typed protocol.
    pub members: &'a [String],
}

/// Actual target/profile length limits after all transformations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindingNameLimitsV1 {
    /// Full identifier ceiling in UTF-8 bytes.
    pub token: u32,
    /// Complete qualified-name ceiling in UTF-8 bytes.
    pub qualified: u64,
    /// Complete transformed artifact-path ceiling in UTF-8 bytes.
    pub path: u64,
}
