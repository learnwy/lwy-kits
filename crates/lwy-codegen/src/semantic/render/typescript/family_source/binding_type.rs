//! Portable declarations refer to exact public binder methods and concrete arguments.
use super::super::{
    native_types::*, representation::*, text::TypeScriptTokenV1 as T, tokens::Tokens,
};
use super::{model::*, syntax::*};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(in crate::semantic::render::typescript) fn binding_type<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("Extract<ReturnType<typeof binder.", owner)?;
    let types = input.types;
    match &ty.source.storage {
        StorageIr::Scalar(storage) => {
            tokens.identifier(
                primitive_method(storage)
                    .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(mismatch()))?,
                owner,
            )?;
            if let Some(kind) = integer_kind(storage) {
                tokens.syntax("<", owner)?;
                tokens.string(kind, owner)?;
                tokens.syntax(">", owner)?;
            } else if matches!(
                storage,
                ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words
            ) {
                tokens.syntax("<", owner)?;
                tokens.push(
                    T::Unsigned(if matches!(storage, ScalarStorage::Binary32Bits) {
                        32
                    } else {
                        64
                    }),
                    owner,
                )?;
                tokens.syntax(">", owner)?;
            }
        }
        StorageIr::Root(RootPayload::Record { fields, .. }) => {
            tokens.syntax("record<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(",", owner)?;
            field_types(tokens, fields, types, &input.namespaces, owner)?;
            tokens.syntax(">", owner)?;
        }
        StorageIr::Root(RootPayload::Tuple(children)) => {
            tokens.syntax("tuple<", owner)?;
            tuple(tokens, children, types, owner)?;
            tokens.syntax(">", owner)?;
        }
        StorageIr::Root(RootPayload::Newtype { underlying, .. }) => {
            tokens.syntax("newtype<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(",", owner)?;
            child(tokens, *underlying, types, owner)?;
            tokens.syntax(">", owner)?;
        }
        StorageIr::Root(RootPayload::Array { element, length }) => {
            tokens.syntax("array<", owner)?;
            child(tokens, *element, types, owner)?;
            tokens.syntax(",", owner)?;
            tokens.push(T::Unsigned(*length), owner)?;
            tokens.syntax("n>", owner)?;
        }
        StorageIr::Root(RootPayload::List(element) | RootPayload::Set(element)) => {
            tokens.syntax(
                if matches!(ty.source.storage, StorageIr::Root(RootPayload::List(_))) {
                    "list<"
                } else {
                    "set<"
                },
                owner,
            )?;
            child(tokens, *element, types, owner)?;
            tokens.syntax(">", owner)?;
        }
        StorageIr::Root(RootPayload::Map { key, value }) => {
            tokens.syntax("map<", owner)?;
            child(tokens, *key, types, owner)?;
            tokens.syntax(",", owner)?;
            child(tokens, *value, types, owner)?;
            tokens.syntax(">", owner)?;
        }
        StorageIr::Root(RootPayload::Sum(SumStorage::Result { value, error })) => {
            tokens.syntax("result<", owner)?;
            child(tokens, *value, types, owner)?;
            tokens.syntax(",", owner)?;
            child(tokens, *error, types, owner)?;
            tokens.syntax(">", owner)?;
        }
        StorageIr::Root(RootPayload::Sum(
            SumStorage::Option { value }
            | SumStorage::Nullable { value }
            | SumStorage::Presence { value },
        )) => {
            tokens.syntax("absence<", owner)?;
            child(tokens, *value, types, owner)?;
            tokens.syntax(",", owner)?;
            tokens.string(
                match ty.source.storage {
                    StorageIr::Root(RootPayload::Sum(SumStorage::Option { .. })) => "option",
                    StorageIr::Root(RootPayload::Sum(SumStorage::Nullable { .. })) => "nullable",
                    _ => "presence",
                },
                owner,
            )?;
            tokens.syntax(">", owner)?;
        }
        StorageIr::Root(RootPayload::Enum { cases, .. }) => {
            tokens.syntax("nominalSum<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(",readonly [", owner)?;
            for (index, _) in cases.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                tokens.syntax("readonly []", owner)?;
            }
            tokens.syntax("]>", owner)?;
        }
        StorageIr::Root(RootPayload::Union { cases, .. }) => {
            tokens.syntax("nominalSum<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(",readonly [", owner)?;
            for (index, case) in cases.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                field_types(tokens, &case.fields, types, &input.namespaces, owner)?;
            }
            tokens.syntax("]>", owner)?;
        }
        StorageIr::Root(RootPayload::Sum(SumStorage::Outcome { value, error })) => {
            tokens.syntax("nominalSum<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(",readonly [readonly [", owner)?;
            child(tokens, *value, types, owner)?;
            tokens.syntax("],readonly [", owner)?;
            child(tokens, *error, types, owner)?;
            tokens.syntax("],readonly [],readonly [],readonly [],readonly []]>", owner)?;
        }
        StorageIr::Range { integer } => {
            let integer = find(*integer, types, owner)?;
            let StorageIr::Scalar(storage) = &integer.source.storage else {
                return owner.reject(mismatch());
            };
            let Some(kind) = integer_kind(storage) else {
                return owner.reject(mismatch());
            };
            tokens.syntax("range<", owner)?;
            tokens.string(kind, owner)?;
            tokens.syntax(">", owner)?;
        }
        _ => return owner.reject(mismatch()),
    }
    tokens.syntax(">,{kind:\"ok\"}>[\"value\"]", owner)?;
    if matches!(
        ty.source.storage,
        StorageIr::Scalar(ScalarStorage::RegexRoot)
    ) {
        tokens.syntax("&{readonly storedRepresentation:", owner)?;
        qualified(
            tokens,
            input.namespaces.runtime,
            "ValueRepresentationV1",
            owner,
        )?;
        tokens.syntax("<", owner)?;
        tokens.identifier(ty.name, owner)?;
        tokens.syntax(">}", owner)?;
    }
    Ok(())
}
