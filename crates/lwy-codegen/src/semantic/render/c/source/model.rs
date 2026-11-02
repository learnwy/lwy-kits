//! Source-neutral C36 inputs. Structural callers cannot mint execution authority.
use crate::semantic::{
    graph::{Digest, OriginId, RenderSymbolId, Revision, TypeId},
    native_declarations::*,
    request::OriginTable,
    symbol::{ArtifactFile, EmittedSymbol},
    target_resource::{SourceTargetWorkV1, WorkIdentity},
    target_types::TargetRenderOptionsV1,
};
/// Full logical inventory entry. Derived keys retain their original owner/revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CSourceKeyEntry {
    /// Positive typed image-local key.
    pub key: CSourceSymbolKey,
    /// Original declaration, when one exists.
    pub declaration: Option<RenderSymbolId>,
    /// Complete concrete specialization arguments.
    pub type_arguments: Vec<TypeId>,
    /// Exact origin in the original request.
    pub origin: OriginId,
    /// Full logical owner revision/content.
    pub owner: Revision,
    /// Positive native entry revision, independent of runtime ABI.
    pub native_revision: u64,
    /// Owner key for derived frame/field entries, never a pointer.
    pub parent: Option<CSourceSymbolKey>,
    /// Exact member/field ordinal within that owner.
    pub member: u32,
}
/// Ordinary source type and its linked signature, if callable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CSourceTypeDeclaration {
    /// Original graph type.
    pub ty: TypeId,
    /// Canonical concrete shape key.
    pub shape: CSourceSymbolKey,
    /// Exact public Value identity, not inferred from TypeId.
    pub value_id: u64,
    /// Positive representation revision.
    pub revision: u64,
    /// Linked function contract for callable types.
    pub signature: Option<CSourceSymbolKey>,
    /// Monotone explicit linked view edges.
    pub widen_to: Vec<TypeId>,
}
/// Closed non-owning C frame field kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CControlFieldKind {
    /// Program/control ordinal.
    U32,
    /// Bounded counter.
    U64,
    /// Managed local locator.
    SlotLocator,
    /// Prepared invocation locator.
    PendingLocator,
    /// Lexical region locator.
    RegionLocator,
    /// Group locator.
    GroupLocator,
}
/// No Value/context/authority/pointer may be stored in a control field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CControlField {
    /// Positive semantic field ID, in declared order.
    pub id: u32,
    /// Closed field kind.
    pub kind: CControlFieldKind,
    /// Positive fixed array length.
    pub length: u32,
}
/// Concrete source frame declaration, without any body/code address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CFrameDeclaration {
    /// Concrete code identity.
    pub code: CSourceSymbolKey,
    /// Concrete implementation signature.
    pub signature: CSourceSymbolKey,
    /// Ordered ordinary captures.
    pub captures: Vec<TypeId>,
    /// Ordered managed local shape keys.
    pub locals: Vec<CSourceSymbolKey>,
    /// Non-owning control storage.
    pub fields: Vec<CControlField>,
    /// Entry declaration key returned to P8.
    pub entry: CSourceSymbolKey,
    /// Resume declaration key returned to P8.
    pub resume: CSourceSymbolKey,
    /// Actual frame layout key.
    pub frame_layout: CSourceSymbolKey,
    /// Actual selected charge schedule key.
    pub charge_schedule: CSourceSymbolKey,
}
/// Finite source-type input. This first structural join selects pure Value/linked types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CSourceDeclarations {
    /// Exactly lwy.c.source-declarations.v1.
    pub schema: String,
    /// Full original generation identity.
    pub input_identity: Digest,
    /// Canonical full logical inventory.
    pub keys: Vec<CSourceKeyEntry>,
    /// Exact type map.
    pub types: Vec<CSourceTypeDeclaration>,
    /// Exact ordered frame declarations.
    pub frames: Vec<CFrameDeclaration>,
    /// Original request provenance, never invented by the renderer.
    pub origins: OriginTable,
}
/// Original native selection plus exact old C ABI inputs.
pub struct CSourceHelperSelection<'s, 'd, 'a> {
    /// Native admitted selection under the original work attempt.
    pub native: &'s CSourceNativeSelectionV1<'d, 'a>,
    /// Exact original selected projection.
    pub requirements: &'s CNativeSelectionRequirementsV1,
}
/// Explicit source render inputs; no filesystem/environment/toolchain discovery.
pub struct CSourceRenderOptions<'s, 'd, 'a> {
    /// Existing C options by borrow. No new legacy meter is opened.
    pub c: &'s super::super::CRenderOptions<'s>,
    /// Existing controlled structural validator inputs, without A77 bindings.
    pub structural: &'s TargetRenderOptionsV1,
    /// Separate source/native selection.
    pub helpers: CSourceHelperSelection<'s, 'd, 'a>,
}
/// Exact emitted native prototype projection (a typedef, never a body).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CSourceNativeProjection {
    /// Finite function or callback spelling; strict reader checks the selection.
    pub native_id: String,
    /// Actual generated typedef symbol.
    pub target: EmittedSymbol,
}
/// Actual emitted source key symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CSourceSymbol {
    /// Exact caller logical key, never reconstructed by P8.
    pub key: CSourceSymbolKey,
    /// Declaration kind; callback types are not executable body symbols.
    pub role: CSourceSymbolRoleV1,
    /// Actual declared symbol.
    pub target: EmittedSymbol,
}
/// Structural C declarations, kept distinct from P8's future body symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CSourceSymbolRoleV1 {
    /// Ordinary Value handle declaration.
    ValueType,
    /// Header-owned native key alias.
    KeyType,
    /// Concrete non-owning control struct.
    ControlLayout,
    /// Exact entry/resume native callback typedef, never a body implementation.
    CallbackType,
}
/// Exact type/schema symbol agreement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CSourceTypeSymbols {
    /// Original graph type.
    pub ty: TypeId,
    /// Actual Value handle declaration.
    pub value: EmittedSymbol,
    /// Real schema-building function in the type source file.
    pub schema: EmittedSymbol,
}
/// Strict source-family companion; legacy CModuleApi v1 stays unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CSourceModuleApiV1 {
    /// Exactly lwy.c.source-module.v1.
    pub schema: String,
    /// Full generation input.
    pub input_identity: Digest,
    /// Full key inventory.
    pub key_inventory: Digest,
    /// Actual APP resource bytes identity.
    pub native_resource: Digest,
    /// Original exact package payload lock.
    pub package_payload: Digest,
    /// Original exact native profile lock.
    pub profile: Digest,
    /// Header path.
    pub header: String,
    /// Type/schema source path.
    pub source: String,
    /// Actual header digest.
    pub header_content: Digest,
    /// Actual source digest.
    pub source_content: Digest,
    /// Real emitted symbols.
    pub symbols: Vec<CSourceSymbol>,
    /// Real emitted native typedefs.
    pub native: Vec<CSourceNativeProjection>,
    /// Real type/schema operations.
    pub types: Vec<CSourceTypeSymbols>,
}
/// Private emitted owner establishes structural declarations only.
pub struct CSourceTypes {
    pub(super) files: Vec<ArtifactFile>,
    pub(super) api: CSourceModuleApiV1,
    pub(super) identity: WorkIdentity,
}
impl CSourceTypes {
    /// Read files only under the same original attempt and matching current selection.
    pub fn files<'a>(
        &'a self,
        options: &CSourceRenderOptions<'_, '_, '_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'a [ArtifactFile], CNativeDeclarationErrorV1> {
        owner
            .check_identity(&self.identity)
            .map_err(crate::semantic::native_declarations::admission::mapped)?;
        super::contract::selection(options, owner)?;
        Ok(&self.files)
    }
}
