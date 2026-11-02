//! Native DTOs are structural host inputs, never live checked source capabilities.
use super::{catalogue::FunctionId, ids::*};
use crate::semantic::{
    graph::Digest,
    request::{HelperContract, RenderAbiContract},
};
/// Closed native base types. Typedef callback bases are already function pointers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CNativeBaseV1 {
    /// C void.
    Void,
    /// C bool.
    Bool,
    /// C size_t.
    Size,
    /// Exact uint32_t.
    U32,
    /// Exact uint64_t.
    U64,
    /// Header-owned nominal declaration.
    Nominal(NativeTypeId),
    /// Only Resume/Allocate/Deallocate are native typedef bases.
    Callback(CallbackId),
}
/// One pointer layer, ordered innermost first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CNativePointerCvV1 {
    /// Mutable pointer.
    Mutable,
    /// Const pointer.
    Const,
}
/// Closed native type reference, maximum two pointer layers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeTypeRefV1 {
    /// Finite base.
    pub base: CNativeBaseV1,
    /// Qualification before pointer formation.
    pub base_const: bool,
    /// Ordered pointer layers.
    pub pointers: Vec<CNativePointerCvV1>,
}
/// Native prototype, distinct from source-neutral DeclSignature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativePrototypeV1 {
    /// Ordered native parameters, empty means (void).
    pub parameters: Vec<CNativeTypeRefV1>,
    /// Exact native result.
    pub result: CNativeTypeRefV1,
}
/// Immutable admitted function row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeFunctionV1 {
    /// Closed symbol identity.
    pub id: FunctionId,
    /// Original owner header.
    pub header: HeaderId,
    /// Exact native prototype.
    pub prototype: CNativePrototypeV1,
}
/// Immutable admitted callback row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeCallbackV1 {
    /// Callback identity.
    pub id: CallbackId,
    /// Owner header.
    pub header: HeaderId,
    /// Exact native prototype.
    pub prototype: CNativePrototypeV1,
}
/// Native declaration form, not a layout assertion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CNativeTypeFormV1 {
    /// Header-defined struct.
    Record,
    /// C enum.
    Enum,
    /// Nominal typedef alias.
    Alias,
    /// Pointer-only incomplete declaration.
    Opaque,
}
/// Header-owned nominal declaration; members remain in the real header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeTypeV1 {
    /// Finite nominal identity.
    pub id: NativeTypeId,
    /// Declaring header.
    pub header: HeaderId,
    /// Nominal form.
    pub form: CNativeTypeFormV1,
}
/// Exact artifact role. Declaration order fixes lock order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CNativeArtifactRoleV1 {
    /// Complete portable JSON resource.
    Resource,
    /// One exact transitive header.
    Header(HeaderId),
    /// Native archive, verified by host.
    CoreArchive,
    /// Package configuration.
    PackageConfig,
    /// Complete length-framed export-file set, verified by host.
    PackageTargets,
    /// Version configuration.
    PackageVersionConfig,
}
/// Exact byte identity supplied independently by the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeArtifactLockV1 {
    /// Closed artifact role.
    pub role: CNativeArtifactRoleV1,
    /// Full SHA256.
    pub content: Digest,
    /// Positive complete size.
    pub bytes: u64,
}
/// Native archive lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CNativeLaneV1 {
    /// Ordinary build.
    Normal,
    /// Matching ASan/UBSan build.
    AddressUndefinedSanitized,
}
/// Host-verified complete build/profile locks; no discovery/defaults occur here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeBuildLockV1 {
    /// Exact APP source closure.
    pub app_source: Digest,
    /// Complete package payload.
    pub package_payload: Digest,
    /// Compiler identity.
    pub toolchain: Digest,
    /// SDK/CRT identity.
    pub sdk_crt: Digest,
    /// All ABI-affecting flags/policies.
    pub abi_flags: Digest,
    /// Complete selected profile.
    pub profile: Digest,
    /// Matching native lane.
    pub lane: CNativeLaneV1,
    /// Existing ABI contract.
    pub abi: RenderAbiContract,
}
/// Single supported portable surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CNativeSurfaceV1 {
    /// Accepted C36 pure first-witness catalogue.
    C01V1,
}
/// Actual selected package observation; the host verifies opaque artifact payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativePackageBindingV1 {
    /// Actual canonical package version.
    pub package_version: String,
    /// Independently versioned catalogue, currently one.
    pub catalogue_revision: u32,
    /// Exact portable surface.
    pub surface: CNativeSurfaceV1,
    /// Complete sorted artifact set.
    pub artifacts: Vec<CNativeArtifactLockV1>,
    /// Original build association.
    pub build: CNativeBuildLockV1,
}
/// Header bytes from the actual selected package.
pub struct CNativeHeaderBytesV1<'a> {
    /// Finite header.
    pub id: HeaderId,
    /// Actual complete bytes.
    pub bytes: &'a [u8],
}
/// Untrusted resource bytes and host-selected actual package inputs.
pub struct CNativeCandidateV1<'a> {
    /// Actual complete resource including final LF.
    pub resource_bytes: &'a [u8],
    /// Exact sorted transitive header bytes.
    pub headers: &'a [CNativeHeaderBytesV1<'a>],
    /// Host observation, independent of resource assertions.
    pub actual: &'a CNativePackageBindingV1,
}
/// C36 canonical symbol category and image-local identity; never a native address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CSourceSymbolKey {
    /// Category in the C36 canonical inventory.
    pub category: CSourceKeyCategoryV1,
    /// Positive image-local inventory ordinal.
    pub id: u32,
}
/// Closed C36 key categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CSourceKeyCategoryV1 {
    /// Concrete shape.
    Shape,
    /// Concrete signature.
    Signature,
    /// Finite executing effects.
    EffectSet,
    /// Source operation.
    Operation,
    /// Compiled code.
    Code,
    /// Control-frame layout.
    FrameLayout,
    /// Positive charge schedule.
    ChargeSchedule,
    /// Work counter.
    Counter,
    /// Source revision.
    SourceRevision,
    /// Source declaration.
    SourceDeclaration,
    /// Source origin.
    Origin,
    /// Native resource kind.
    ResourceKind,
    /// Plan identity.
    Plan,
    /// Component declaration.
    Component,
    /// Event declaration.
    Event,
    /// Private slot.
    Slot,
}
/// Native use site. No synthetic source Fn signature for management calls.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CNativeUseSiteV1 {
    /// Atomic image registration.
    ImageBind,
    /// Native export preparation.
    ExportPrepare,
    /// Host entry lifecycle.
    HostEntry,
    /// Host observation.
    HostObserve,
    /// Host retirement.
    HostRetire,
    /// Original root Work composition.
    OriginalWorkHost,
    /// Genuine source projection, supplied structurally by its owning caller.
    SourceOperation {
        /// Exact concrete code.
        code: CSourceSymbolKey,
        /// Exact operation in the canonical input inventory.
        operation: CSourceSymbolKey,
    },
}
/// One selected native call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeUseV1 {
    /// Finite function.
    pub function: FunctionId,
    /// Original native/source site.
    pub site: CNativeUseSiteV1,
}
/// Complete original live projection; DTO equality alone conveys no source authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CNativeSelectionRequirementsV1 {
    /// Full C36 generation input identity.
    pub input_identity: Digest,
    /// Full canonical key-inventory identity.
    pub key_inventory: Digest,
    /// Exact sorted source selectors.
    pub source_selectors: Vec<CSourceHelperApi>,
    /// Exact sorted support selectors.
    pub support: Vec<CSourceSupportApiV1>,
    /// Full original source-neutral contracts, independent of native prototypes.
    pub semantic_helpers: Vec<HelperContract>,
    /// Sorted (site,function) use set.
    pub uses: Vec<CNativeUseV1>,
    /// Exact selected nominal declarations.
    pub data_types: Vec<NativeTypeId>,
    /// Exact selected callbacks.
    pub callbacks: Vec<CallbackId>,
}
/// Independently approved original package and live requirements.
pub struct CNativeExpectedV1 {
    /// Original package/build, never derived from candidate under test.
    pub original: CNativePackageBindingV1,
    /// Original complete selected requirements.
    pub requirements: CNativeSelectionRequirementsV1,
}
/// Closed native admission errors. No raw candidate text is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CNativeDeclarationErrorV1 {
    /// Invalid wire shape.
    Malformed,
    /// Noncanonical encoding/order.
    NonCanonical,
    /// Unknown resource schema.
    UnknownSchema,
    /// Unknown catalogue/surface revision.
    UnknownCatalogue,
    /// Unimplemented selected provider.
    UnsupportedSelection,
    /// Duplicate key/row.
    Duplicate,
    /// Incomplete catalogue.
    MissingDeclaration,
    /// Extra catalogue row.
    UnexpectedDeclaration,
    /// Unknown nominal/base type.
    UnknownType,
    /// Native prototype differs from independent catalogue.
    NativePrototypeMismatch,
    /// Actual header bytes differ.
    HeaderMismatch,
    /// Package/artifact association differs.
    PackageMismatch,
    /// Selected native profile differs.
    ProfileMismatch,
    /// Selected use set differs.
    SelectionMismatch,
    /// Full input/key/request association differs.
    SourceAssociationMismatch,
    /// Source-neutral helper signature differs.
    SemanticSignatureMismatch,
    /// Bounded work/storage/format limit.
    Limit,
    /// Original sticky cancellation.
    Cancelled,
    /// Original sticky source invalidation.
    Invalidated,
}
