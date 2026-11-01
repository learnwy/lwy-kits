//! Generated selection calls genuine public binder families in dependency order.
use super::super::{
    native_types::*, representation::*, text::TypeScriptTokenV1 as T, tokens::Tokens,
};
use crate::semantic::{
    graph::*, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(super) fn property<'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("readonly ", owner)?;
    tokens.string(name, owner)?;
    tokens.syntax(":", owner)
}

pub(super) fn profile_type<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("profile.types[", owner)?;
    tokens.string(ty.name, owner)?;
    tokens.syntax("]", owner)
}

/// Child recipes reference genuine original-owner declarations, including forward edges.
pub(in crate::semantic::render::typescript) fn representation<'a>(
    tokens: &mut Tokens<'a>,
    id: TypeId,
    types: &'a [NativeType<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    find(id, types, owner)?;
    for (index, ty) in types.iter().enumerate() {
        owner.unit()?;
        if ty.source.id == id {
            declaration(tokens, index, owner)?;
            return tokens.syntax(".value.representation", owner);
        }
    }
    owner.reject(mismatch())
}
pub(super) fn declaration<'a>(
    tokens: &mut Tokens<'a>,
    index: usize,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("r", owner)?;
    let Ok(index) = u64::try_from(index) else {
        return owner.reject(mismatch());
    };
    tokens.push(T::Unsigned(index), owner)
}
/// The same TypeRef is used by declaration and the actual family definition.
pub(super) fn source_type<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    profile_type(tokens, ty, owner)?;
    match &ty.source.storage {
        StorageIr::Scalar(
            ScalarStorage::Binary32Bits
            | ScalarStorage::Binary64Words
            | ScalarStorage::LimbRoot
            | ScalarStorage::DecimalRoot
            | ScalarStorage::RegexRoot,
        )
        | StorageIr::Root(RootPayload::List(_) | RootPayload::Map { .. } | RootPayload::Set(_)) => {
            tokens.syntax(".type", owner)
        }
        StorageIr::Scalar(ScalarStorage::JsonRoot) => tokens.syntax(".types.json", owner),
        _ => Ok(()),
    }
}

pub(super) fn selected_representation<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(ty.binding, owner)?;
    tokens.syntax(".value", owner)?;
    if matches!(
        ty.source.storage,
        StorageIr::Scalar(ScalarStorage::RegexRoot)
    ) {
        return tokens.syntax(".storedRepresentation", owner);
    }
    if !direct_representation(&ty.source.storage) {
        tokens.syntax(".representation", owner)?;
    }
    Ok(())
}

pub(super) fn direct_representation(storage: &StorageIr<'_>) -> bool {
    matches!(
        storage,
        StorageIr::Scalar(
            ScalarStorage::Uninhabited
                | ScalarStorage::Boolean
                | ScalarStorage::UnitToken
                | ScalarStorage::DurationNanos
                | ScalarStorage::Utf8Root
                | ScalarStorage::OctetRoot
                | ScalarStorage::Binary32Bits
                | ScalarStorage::Binary64Words
                | ScalarStorage::CheckedNumber(ScalarKind::Scalar)
        )
    )
}

pub(super) fn primitive_method(storage: &ScalarStorage) -> Option<&'static str> {
    match storage {
        ScalarStorage::Boolean => Some("boolean"),
        ScalarStorage::UnitToken => Some("unit"),
        ScalarStorage::CheckedNumber(ScalarKind::Scalar) => Some("scalar"),
        ScalarStorage::CheckedNumber(_) | ScalarStorage::CheckedBigInt(_) => Some("integer"),
        ScalarStorage::DurationNanos => Some("duration"),
        ScalarStorage::Utf8Root => Some("text"),
        ScalarStorage::OctetRoot => Some("bytes"),
        ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words => Some("binary"),
        ScalarStorage::LimbRoot => Some("bigInt"),
        ScalarStorage::DecimalRoot => Some("decimal"),
        ScalarStorage::RegexRoot => Some("regex"),
        ScalarStorage::JsonRoot => Some("json"),
        ScalarStorage::Uninhabited => Some("never"),
    }
}

pub(in crate::semantic::render::typescript) fn integer_kind(
    storage: &ScalarStorage,
) -> Option<&'static str> {
    let (ScalarStorage::CheckedNumber(kind) | ScalarStorage::CheckedBigInt(kind)) = storage else {
        return None;
    };
    match kind {
        ScalarKind::Int8 => Some("Int8"),
        ScalarKind::Int16 => Some("Int16"),
        ScalarKind::Int32 => Some("Int32"),
        ScalarKind::Int64 => Some("Int64"),
        ScalarKind::UInt8 => Some("UInt8"),
        ScalarKind::UInt16 => Some("UInt16"),
        ScalarKind::UInt32 => Some("UInt32"),
        ScalarKind::UInt64 => Some("UInt64"),
        _ => None,
    }
}

pub(super) fn type_ref<'a>(
    tokens: &mut Tokens<'a>,
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    qualified(tokens, ports.values, "TypeRef", owner)
}

pub(super) fn temporary<'a>(
    tokens: &mut Tokens<'a>,
    index: usize,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("q", owner)?;
    let Ok(index) = u64::try_from(index) else {
        return owner.reject(mismatch());
    };
    tokens.push(T::Unsigned(index), owner)
}

pub(super) fn field_types<'a>(
    tokens: &mut Tokens<'a>,
    fields: &[RenderedField],
    types: &'a [NativeType<'a>],
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("readonly [", owner)?;
    for (index, field) in fields.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        if field.optional {
            qualified(tokens, ports.standard, "AbsenceValue", owner)?;
            tokens.syntax("<", owner)?;
        }
        child(tokens, field.ty, types, owner)?;
        if field.optional {
            tokens.syntax(",\"presence\">", owner)?;
        }
    }
    tokens.syntax("]", owner)
}
