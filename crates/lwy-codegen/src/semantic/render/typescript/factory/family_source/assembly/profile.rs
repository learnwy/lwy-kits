//! Generated selection calls genuine public binder families in dependency order.
use crate::semantic::render::typescript::{
    native_types::{self, *},
    representation::*,
    tokens::Tokens,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

use crate::semantic::render::typescript::family_source::{model::*, syntax::*};
/// Type/profile declarations do not create public Work, Store or wrapper access.
pub(in crate::semantic::render::typescript) fn profile<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("readonly types:{", owner)?;
    for ty in input.types {
        owner.unit()?;
        property(tokens, ty.name, owner)?;
        match &ty.source.storage {
            StorageIr::Scalar(value) => {
                crate::semantic::render::typescript::family_source::scalar::profile(
                    tokens,
                    value,
                    &input.namespaces,
                    owner,
                )?;
            }
            StorageIr::Root(RootPayload::List(_)) => {
                tokens.syntax("{readonly type:", owner)?;
                type_ref(tokens, &input.namespaces, owner)?;
                tokens.syntax(";readonly maximum:bigint}", owner)?;
            }
            StorageIr::Root(RootPayload::Map { .. } | RootPayload::Set(_)) => {
                tokens.syntax("{readonly type:", owner)?;
                type_ref(tokens, &input.namespaces, owner)?;
                tokens.syntax(";readonly maximum:bigint;readonly key:", owner)?;
                qualified(tokens, input.namespaces.values, "HashKey", owner)?;
                tokens.syntax("}", owner)?;
            }
            StorageIr::Root(
                RootPayload::Tuple(_)
                | RootPayload::Array { .. }
                | RootPayload::Record { .. }
                | RootPayload::Newtype { .. }
                | RootPayload::Enum { .. }
                | RootPayload::Union { .. }
                | RootPayload::Sum(
                    SumStorage::Option { .. }
                    | SumStorage::Nullable { .. }
                    | SumStorage::Presence { .. }
                    | SumStorage::Result { .. }
                    | SumStorage::Outcome { .. },
                ),
            ) => {
                type_ref(tokens, &input.namespaces, owner)?;
            }
            StorageIr::Range { .. } => type_ref(tokens, &input.namespaces, owner)?,
            StorageIr::Codec { value, profile } => {
                qualified(tokens, input.namespaces.runtime, "CodecValueTypeV1", owner)?;
                tokens.syntax("<", owner)?;
                let child = native_types::find(*value, input.types, owner)?;
                tokens.identifier(child.name, owner)?;
                native_types::codec_profile_argument(tokens, profile, owner)?;
                tokens.syntax(">", owner)?;
            }
            _ => return owner.reject(mismatch()),
        }
        tokens.syntax(";", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::profile(tokens, input, owner)?;
    tokens.syntax("};readonly optionalFields:{", owner)?;
    for ty in input.types {
        owner.unit()?;
        let StorageIr::Root(RootPayload::Record { fields, .. }) = &ty.source.storage else {
            continue;
        };
        property(tokens, ty.name, owner)?;
        tokens.syntax("{", owner)?;
        for field in *fields {
            owner.unit()?;
            if !field.optional {
                continue;
            }
            property(tokens, &field.name, owner)?;
            type_ref(tokens, &input.namespaces, owner)?;
            tokens.syntax(";", owner)?;
        }
        tokens.syntax("};", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::optional_fields(
        tokens, input, owner,
    )?;
    tokens.syntax("};", owner)?;
    crate::semantic::render::typescript::family_source::shapes::optional_profile(
        tokens, input, owner,
    )
}

pub(in crate::semantic::render::typescript) fn declarations<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    first_label: u32,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    native_types::declarations(tokens, input.types, &input.namespaces, first_label, owner)?;
    tokens.syntax("export interface ", owner)?;
    tokens.identifier(input.representations_name, owner)?;
    tokens.syntax("{", owner)?;
    for ty in input.types {
        owner.unit()?;
        property(tokens, ty.name, owner)?;
        qualified(
            tokens,
            input.namespaces.runtime,
            "ValueRepresentationV1",
            owner,
        )?;
        tokens.syntax("<", owner)?;
        tokens.identifier(ty.name, owner)?;
        tokens.syntax(">;", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::representations(
        tokens, input, owner,
    )?;
    tokens.syntax("}\n", owner)
}

pub(in crate::semantic::render::typescript) fn tuple_names<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("readonly tupleNames:{", owner)?;
    for ty in input.types {
        owner.unit()?;
        let StorageIr::Root(RootPayload::Tuple(elements)) = &ty.source.storage else {
            continue;
        };
        property(tokens, ty.name, owner)?;
        tokens.syntax("readonly [", owner)?;
        for (index, _) in elements.iter().enumerate() {
            owner.unit()?;
            if index != 0 {
                tokens.syntax(",", owner)?;
            }
            tokens.syntax("string", owner)?;
        }
        tokens.syntax("];", owner)?;
    }
    crate::semantic::render::typescript::family_source::support::tuple_names(tokens, input, owner)?;
    tokens.syntax("};", owner)
}
