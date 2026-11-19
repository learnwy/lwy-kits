//! Typed Codec family inputs are admitted separately from the canonical type profile.
use crate::semantic::render::typescript::family_source::{model::*, syntax::*};
use crate::semantic::render::typescript::{
    native_types::*, representation::*, support_images::*, tokens::Tokens,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(in crate::semantic::render::typescript) fn selection_types<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    selection_types_impl(tokens, input, false, owner)
}
pub(in crate::semantic::render::typescript) fn selection_types_v2<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    selection_types_impl(tokens, input, true, owner)
}
fn selection_types_impl<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    _public: bool,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    let mut any = false;
    for ty in input.types {
        owner.unit()?;
        any |= matches!(ty.source.storage, StorageIr::Codec { .. });
    }
    if !any {
        return Ok(false);
    }
    tokens.syntax("export interface LwyCodecSelections{", owner)?;
    for ty in input.types {
        owner.unit()?;
        let StorageIr::Codec { value, profile } = &ty.source.storage else {
            continue;
        };
        tokens.syntax("readonly ", owner)?;
        tokens.string(ty.name, owner)?;
        tokens.syntax(":{readonly requirement:", owner)?;
        qualified(
            tokens,
            input.namespaces.runtime,
            "CodecFamilyRequirementV1",
            owner,
        )?;
        tokens.syntax(";readonly selections:readonly ", owner)?;
        qualified(
            tokens,
            input.namespaces.runtime,
            "CodecSelectionSourceV1",
            owner,
        )?;
        tokens.syntax("<", owner)?;
        child(tokens, *value, input.types, owner)?;
        codec_profile_argument(tokens, profile, owner)?;
        tokens.syntax(">[]", owner)?;
        tokens.syntax("};", owner)?;
    }
    tokens.syntax("}\n", owner)?;
    Ok(true)
}
fn normalized(
    reference: CodecReference,
    support: &[SupportImage<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CodecReference, SourceTypeRenderErrorV1> {
    match reference {
        CodecReference::Graph(_) => Ok(reference),
        CodecReference::Support(index) => {
            let Some(image) = support.get(index) else {
                return owner.reject(mismatch());
            };
            match image.kind {
                SupportKind::Alias(id) => Ok(CodecReference::Graph(id)),
                SupportKind::Stored => Ok(reference),
                _ => owner.reject(mismatch()),
            }
        }
    }
}
fn same(a: CodecReference, b: CodecReference) -> bool {
    match (a, b) {
        (CodecReference::Graph(a), CodecReference::Graph(b)) => a == b,
        (CodecReference::Support(a), CodecReference::Support(b)) => a == b,
        _ => false,
    }
}
fn representation_for<'a>(
    tokens: &mut Tokens<'a>,
    reference: CodecReference,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match reference {
        CodecReference::Graph(id) => representation(tokens, id, input.types, owner),
        CodecReference::Support(index) => {
            let Some(image) = input.support.get(index) else {
                return owner.reject(mismatch());
            };
            crate::semantic::render::typescript::family_source::support::representation(
                tokens,
                crate::semantic::render::typescript::signature_plan::ReferencePlan::Supplied(
                    &image.definition.reference,
                ),
                input,
                crate::semantic::render::typescript::family_source::support::RepresentationUse::DeclaredValue,
                owner,
            )
        }
    }
}
pub(in crate::semantic::render::typescript) fn select<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    input: &FamilyInput<'a>,
    supports: &[CodecSupport],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    select_impl(tokens, ty, input, supports, false, owner)
}

/// V2 uses the independently selected real public construction facade.
pub(in crate::semantic::render::typescript) fn select_v2<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    input: &FamilyInput<'a>,
    supports: &[CodecSupport],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    select_impl(tokens, ty, input, supports, true, owner)
}

fn select_impl<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    input: &FamilyInput<'a>,
    supports: &[CodecSupport],
    public: bool,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let StorageIr::Codec { value, profile } = &ty.source.storage else {
        return owner.reject(mismatch());
    };
    let mut chosen = None;
    for support in supports {
        owner.unit()?;
        let Some(codec) = owner.request().codecs.get(support.request_index) else {
            return owner.reject(mismatch());
        };
        if codec.root != *value || codec.identity.profile != *profile {
            continue;
        }
        let pair = (
            normalized(support.bytes, input.support, owner)?,
            normalized(support.json, input.support, owner)?,
        );
        if let Some((bytes, json)) = chosen {
            if !same(bytes, pair.0) || !same(json, pair.1) {
                return owner.reject(mismatch());
            }
        } else {
            chosen = Some(pair);
        }
    }
    let Some((bytes, json)) = chosen else {
        return owner.reject(mismatch());
    };
    if public {
        tokens.push(
            crate::semantic::render::typescript::text::TypeScriptTokenV1::CodecCall {
                namespace: input.namespaces.runtime,
                entry: None,
                export: crate::semantic::target_resource::CodecRuntimeSignatureV1::Family,
            },
            owner,
        )?;
        tokens.syntax("binder,", owner)?;
    } else {
        tokens.syntax("binder.codecValueFamily(", owner)?;
    }
    profile_type(tokens, ty, owner)?;
    tokens.syntax(",codecs[", owner)?;
    tokens.string(ty.name, owner)?;
    tokens.syntax("].requirement,codecs[", owner)?;
    tokens.string(ty.name, owner)?;
    tokens.syntax("].selections,{value:", owner)?;
    representation(tokens, *value, input.types, owner)?;
    tokens.syntax(",bytes:", owner)?;
    representation_for(tokens, bytes, input, owner)?;
    tokens.syntax(",json:", owner)?;
    representation_for(tokens, json, input, owner)?;
    tokens.syntax(",codec:", owner)?;
    let mut index = None;
    for (at, candidate) in input.types.iter().enumerate() {
        owner.unit()?;
        if candidate.source.id == ty.source.id {
            index = Some(at);
        }
    }
    declaration(
        tokens,
        index.ok_or_else(|| SourceTypeRenderErrorV1::Rejected(mismatch()))?,
        owner,
    )?;
    tokens.syntax(".value,dependencies:[]})", owner)
}
