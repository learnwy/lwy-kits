//! Controlled source-family wire and strict emitted-file read-back.
use super::{model::*, search};
use crate::semantic::native_declarations::admission::{mapped, same, unit, wire_rejection};
use crate::semantic::{
    graph::*,
    native_declarations::*,
    symbol::*,
    target_resource::{SourceTargetWorkV1, closed_wire::*},
};
use CNativeDeclarationErrorV1 as E;
mod codecs {
    use super::*;
    use crate::semantic::target_resource::TargetResourceReadErrorV1 as E;
    wire_units!(CSourceKeyCategoryV1;Shape,Signature,EffectSet,Operation,Code,FrameLayout,ChargeSchedule,Counter,SourceRevision,SourceDeclaration,Origin,ResourceKind,Plan,Component,Event,Slot);
    wire_record!(CSourceSymbolKey;category:CSourceKeyCategoryV1,id:u32);
    wire_record!(CSourceKeyEntry;key:CSourceSymbolKey,declaration:Option<RenderSymbolId>,type_arguments:Vec<TypeId>,origin:OriginId,owner:Revision,native_revision:u64,parent:Option<CSourceSymbolKey>,member:u32);
    wire_record!(CSourceTypeDeclaration;ty:TypeId,shape:CSourceSymbolKey,value_id:u64,revision:u64,signature:Option<CSourceSymbolKey>,widen_to:Vec<TypeId>);
    wire_units!(CControlFieldKind;U32,U64,SlotLocator,PendingLocator,RegionLocator,GroupLocator);
    wire_record!(CControlField;id:u32,kind:CControlFieldKind,length:u32);
    wire_record!(CFrameDeclaration;code:CSourceSymbolKey,signature:CSourceSymbolKey,captures:Vec<TypeId>,locals:Vec<CSourceSymbolKey>,fields:Vec<CControlField>,entry:CSourceSymbolKey,resume:CSourceSymbolKey,frame_layout:CSourceSymbolKey,charge_schedule:CSourceSymbolKey);
    wire_record!(CSourceDeclarations;schema:String,input_identity:Digest,keys:Vec<CSourceKeyEntry>,types:Vec<CSourceTypeDeclaration>,frames:Vec<CFrameDeclaration>,origins:crate::semantic::request::OriginTable);
    wire_units!(CSourceSymbolRoleV1;ValueType,KeyType,ControlLayout,CallbackType);
    wire_record!(CSourceSymbol;key:CSourceSymbolKey,role:CSourceSymbolRoleV1,target:EmittedSymbol);
    wire_record!(CSourceNativeProjection;native_id:String,target:EmittedSymbol);
    wire_record!(CSourceTypeSymbols;ty:TypeId,value:EmittedSymbol,schema:EmittedSymbol);
    wire_record!(CSourceModuleApiV1;schema:String,input_identity:Digest,key_inventory:Digest,native_resource:Digest,package_payload:Digest,profile:Digest,header:String,source:String,header_content:Digest,source_content:Digest,symbols:Vec<CSourceSymbol>,native:Vec<CSourceNativeProjection>,types:Vec<CSourceTypeSymbols>);
    pub(super) struct ImageInput {
        pub input_identity: Digest,
        pub keys: Vec<CSourceKeyEntry>,
    }
    wire_record!(ImageInput;input_identity:Digest,keys:Vec<CSourceKeyEntry>);
}
use codecs::ImageInput;
/// Compute the C36 full inventory/input identity through the original work owner.
/// Structural identity does not authenticate the caller's source facts.
pub fn c_source_key_inventory(
    declarations: &CSourceDeclarations,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Digest, E> {
    let request = owner.request();
    owner
        .with_wire(
            request,
            |k| {
                let frame = ImageInput {
                    input_identity: k.copy(&declarations.input_identity)?,
                    keys: k.copy(&declarations.keys)?,
                };
                let bytes = k.key(&frame)?;
                k.digest(&bytes)
            },
            wire_rejection,
        )
        .map_err(mapped)
}
pub(super) fn encode(
    api: &CSourceModuleApiV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<u8>, E> {
    let request = owner.request();
    owner
        .with_wire(request, |k| k.key(api), wire_rejection)
        .map_err(mapped)
}
/// Strictly read the source companion and actual generated files under the current selection.
/// Unknown/duplicate fields, extra files, altered bytes and native/source disagreement reject.
pub fn c_source_module_api(
    rendered: &CSourceTypes,
    options: &CSourceRenderOptions<'_, '_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CSourceModuleApiV1, E> {
    read_c_source_module_candidate(rendered, &rendered.files, options, owner)
}
/// Read candidate artifacts against a genuine private emitted owner and the same attempt.
pub fn read_c_source_module_candidate(
    rendered: &CSourceTypes,
    files: &[ArtifactFile],
    options: &CSourceRenderOptions<'_, '_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CSourceModuleApiV1, E> {
    owner.check_identity(&rendered.identity).map_err(mapped)?;
    super::contract::selection(options, owner)?;
    if files.len() != 3 {
        return Err(E::Malformed);
    }
    let mut manifest = None;
    let mut header = None;
    let mut source = None;
    for (index, file) in files.iter().enumerate() {
        unit(owner)?;
        for previous in &files[..index] {
            if owner
                .compare_bytes(previous.path.as_bytes(), file.path.as_bytes())
                .map_err(mapped)?
                .is_eq()
            {
                return Err(E::Duplicate);
            }
        }
        let original = search::find(&rendered.files, owner, |original, w| {
            search::scalar(original.kind, file.kind, w)
        })?
        .ok_or(E::MissingDeclaration)?;
        same(
            owner,
            file.path.as_bytes(),
            original.path.as_bytes(),
            E::SourceAssociationMismatch,
        )?;
        let hash = owner.digest(&file.bytes).map_err(mapped)?;
        same(
            owner,
            hash.0.as_bytes(),
            file.content.0.as_bytes(),
            E::SourceAssociationMismatch,
        )?;
        let slot = match file.kind {
            ArtifactKind::Manifest => &mut manifest,
            ArtifactKind::Header => &mut header,
            ArtifactKind::TargetSource => &mut source,
            _ => return Err(E::Malformed),
        };
        if slot.is_some() {
            return Err(E::Duplicate);
        }
        *slot = Some(file);
    }
    let manifest = manifest.ok_or(E::MissingDeclaration)?;
    let request = owner.request();
    let api = owner
        .with_wire(
            request,
            |k| {
                k.decode_with_cleanup::<CSourceModuleApiV1>(&manifest.bytes)
                    .map(|(api, _)| api)
            },
            wire_rejection,
        )
        .map_err(mapped)?;
    let canonical = encode(&api, owner)?;
    same(owner, &manifest.bytes, &canonical, E::NonCanonical)?;
    let original = encode(&rendered.api, owner)?;
    same(owner, &canonical, &original, E::SourceAssociationMismatch)?;
    if api.schema != "lwy.c.source-module.v1" {
        return Err(E::UnknownSchema);
    }
    let expected = options.helpers.native.expected();
    let required = options.helpers.requirements;
    for (a, b) in [
        (&api.input_identity, &required.input_identity),
        (&api.key_inventory, &required.key_inventory),
        (
            &api.native_resource,
            &expected.original.artifacts[0].content,
        ),
        (
            &api.package_payload,
            &expected.original.build.package_payload,
        ),
        (&api.profile, &expected.original.build.profile),
    ] {
        same(
            owner,
            a.0.as_bytes(),
            b.0.as_bytes(),
            E::SourceAssociationMismatch,
        )?;
    }
    for (file, path, content) in [
        (
            header.ok_or(E::MissingDeclaration)?,
            &api.header,
            &api.header_content,
        ),
        (
            source.ok_or(E::MissingDeclaration)?,
            &api.source,
            &api.source_content,
        ),
    ] {
        same(
            owner,
            file.path.as_bytes(),
            path.as_bytes(),
            E::SourceAssociationMismatch,
        )?;
        same(
            owner,
            file.content.0.as_bytes(),
            content.0.as_bytes(),
            E::SourceAssociationMismatch,
        )?;
    }
    // Exact emission is replayed from this private companion only for declaration agreement;
    // caller-supplied native spellings are checked against the closed selection first.
    let mut prior = None;
    for projection in &api.native {
        unit(owner)?;
        if let Some(p) = prior {
            if !owner
                .compare_bytes(p, projection.native_id.as_bytes())
                .map_err(mapped)?
                .is_lt()
            {
                return Err(E::Duplicate);
            }
        }
        prior = Some(projection.native_id.as_bytes());
        let selected = search::find(&required.uses, owner, |u, w| {
            search::text(u.function.spelling(), &projection.native_id, w)
        })?
        .is_some()
            || search::find(&required.callbacks, owner, |c, w| {
                search::text(c.spelling(), &projection.native_id, w)
            })?
            .is_some()
            || search::find(&required.data_types, owner, |t, w| {
                search::text(t.spelling(), &projection.native_id, w)
            })?
            .is_some();
        if !selected {
            return Err(E::SelectionMismatch);
        }
        super::contract::symbol(&projection.target, &api.header, owner)?;
    }
    for s in &api.symbols {
        unit(owner)?;
        super::contract::symbol(&s.target, &api.header, owner)?;
    }
    for t in &api.types {
        unit(owner)?;
        super::contract::symbol(&t.value, &api.header, owner)?;
        super::contract::symbol(&t.schema, &api.header, owner)?;
    }
    owner.poll().map_err(mapped)?;
    Ok(api)
}
