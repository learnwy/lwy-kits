//! Generated selection calls genuine public binder families in dependency order.
use super::super::{
    native_types::{self, *},
    representation::*,
    text::TypeScriptTokenV1 as T,
    tokens::Tokens,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

use super::{model::*, syntax::*};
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
                let definition = match value {
                    ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words => {
                        Some("BinaryDefinitionV1")
                    }
                    ScalarStorage::LimbRoot => Some("BigIntDefinitionV1"),
                    ScalarStorage::DecimalRoot => Some("DecimalDefinitionV1"),
                    ScalarStorage::RegexRoot => Some("RegexDefinitionV1"),
                    ScalarStorage::JsonRoot => Some("JsonDefinitionV1"),
                    ScalarStorage::Uninhabited => None,
                    _ => None,
                };
                if let Some(definition) = definition {
                    if matches!(value, ScalarStorage::RegexRoot) {
                        tokens.syntax("{readonly type:", owner)?;
                        type_ref(tokens, &input.namespaces, owner)?;
                        tokens.syntax(";readonly definition:", owner)?;
                    }
                    qualified(tokens, input.namespaces.runtime, definition, owner)?;
                    if matches!(value, ScalarStorage::RegexRoot) {
                        tokens.syntax("}", owner)?;
                    }
                    if matches!(
                        value,
                        ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words
                    ) {
                        tokens.syntax("<", owner)?;
                        tokens.push(
                            T::Unsigned(if matches!(value, ScalarStorage::Binary32Bits) {
                                32
                            } else {
                                64
                            }),
                            owner,
                        )?;
                        tokens.syntax(">", owner)?;
                    }
                } else {
                    type_ref(tokens, &input.namespaces, owner)?;
                }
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
            _ => return owner.reject(mismatch()),
        }
        tokens.syntax(";", owner)?;
    }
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
    tokens.syntax("};", owner)?;
    super::sums::optional_profile(tokens, input, owner)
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
    tokens.syntax("};", owner)
}
