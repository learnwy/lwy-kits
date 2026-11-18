//! Original-owner declarations join productive graphs before any entry is registered.
use crate::semantic::render::typescript::family_source::shapes::select;
use crate::semantic::render::typescript::family_source::{model::*, syntax::*};
use crate::semantic::render::typescript::tokens::Tokens;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(in crate::semantic::render::typescript) fn registrations<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    registrations_with_codecs(tokens, input, &[], owner)
}

pub(in crate::semantic::render::typescript) fn registrations_with_codecs<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    supports: &[crate::semantic::render::typescript::support_images::CodecSupport],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    registrations_impl(tokens, input, supports, false, owner)
}

pub(in crate::semantic::render::typescript) fn registrations_with_codecs_v2<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    supports: &[crate::semantic::render::typescript::support_images::CodecSupport],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    registrations_impl(tokens, input, supports, true, owner)
}

fn registrations_impl<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    supports: &[crate::semantic::render::typescript::support_images::CodecSupport],
    public: bool,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    // All declarations exist before any child recipe is selected. The APP owner
    // rejects unresolved definitions during module seal and revokes failed groups.
    for (index, ty) in input.types.iter().enumerate() {
        owner.unit()?;
        tokens.syntax("const ", owner)?;
        declaration(tokens, index, owner)?;
        if public
            && matches!(
                ty.source.storage,
                crate::semantic::render::typescript::representation::StorageIr::Codec { .. }
            )
        {
            tokens.syntax("=", owner)?;
            tokens.push(
                crate::semantic::render::typescript::text::TypeScriptTokenV1::CodecCall {
                    namespace: input.namespaces.runtime,
                    entry: None,
                    export: crate::semantic::target_resource::CodecRuntimeSignatureV1::Declaration,
                },
                owner,
            )?;
            tokens.syntax("binder,", owner)?;
            profile_type(tokens, ty, owner)?;
        } else {
            tokens.syntax("=binder.declareValue<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(">(", owner)?;
            source_type(tokens, ty, owner)?;
        }
        tokens.syntax(");if(", owner)?;
        declaration(tokens, index, owner)?;
        tokens.syntax(".kind===\"err\")return ", owner)?;
        declaration(tokens, index, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::declarations(
        tokens, input, owner,
    )?;
    for ty in input.types {
        owner.unit()?;
        if matches!(
            &ty.source.storage,
            crate::semantic::render::typescript::representation::StorageIr::Codec { .. }
        ) {
            continue;
        }
        tokens.syntax("const ", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax("=", owner)?;
        select(tokens, ty, input.types, &input.namespaces, owner)?;
        tokens.syntax(";if(", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax(".kind===\"err\")return ", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::registrations(
        tokens, input, false, owner,
    )?;
    for (index, ty) in input.types.iter().enumerate() {
        owner.unit()?;
        if matches!(
            &ty.source.storage,
            crate::semantic::render::typescript::representation::StorageIr::Codec { .. }
        ) {
            continue;
        }
        tokens.syntax("const ", owner)?;
        temporary(tokens, index, owner)?;
        tokens.syntax("=", owner)?;
        declaration(tokens, index, owner)?;
        tokens.syntax(".value.define(", owner)?;
        selected_representation(tokens, ty, owner)?;
        tokens.syntax(");if(", owner)?;
        temporary(tokens, index, owner)?;
        tokens.syntax(".kind===\"err\")return ", owner)?;
        temporary(tokens, index, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::define(tokens, input, owner)?;
    for ty in input.types {
        owner.unit()?;
        if !matches!(
            &ty.source.storage,
            crate::semantic::render::typescript::representation::StorageIr::Codec { .. }
        ) {
            continue;
        }
        tokens.syntax("const ", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax("=", owner)?;
        if public {
            super::codec::select_v2(tokens, ty, input, supports, owner)?;
        } else {
            super::codec::select(tokens, ty, input, supports, owner)?;
        }
        tokens.syntax(";if(", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax(".kind===\"err\")return ", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::registrations(
        tokens, input, true, owner,
    )?;
    tokens.syntax("const representations:", owner)?;
    tokens.identifier(input.representations_name, owner)?;
    tokens.syntax("={", owner)?;
    for (index, ty) in input.types.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.string(ty.name, owner)?;
        tokens.syntax(":", owner)?;
        selected_representation(tokens, ty, owner)?;
    }
    crate::semantic::render::typescript::family_source::support::selected_representations(
        tokens, input, owner,
    )?;
    tokens.syntax("};\n", owner)
}
