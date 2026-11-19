//! Types shared with the genuine APP ports, with generated nominal leases.
use super::representation::*;
use super::text::TypeScriptTokenV1;
use super::tokens::Tokens;
use crate::semantic::{
    graph::*, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
    validate::*,
};

/// Names come from the module namespace planner, never from a graph-number cast.
pub(in crate::semantic::render::typescript) struct NativeType<'a> {
    pub source: &'a TypeIr<'a>,
    pub name: &'a str,
    pub binding: &'a str,
    pub wrapper: &'a str,
}

pub(in crate::semantic::render::typescript) struct NativeNamespaces<'a> {
    pub runtime: &'a str,
    pub values: &'a str,
    pub standard: &'a str,
}

pub(in crate::semantic::render::typescript) fn mismatch() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Kind,
        diagnostics: vec![],
    }
}

pub(in crate::semantic::render::typescript) fn find<'a>(
    id: TypeId,
    types: &'a [NativeType<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<&'a NativeType<'a>, SourceTypeRenderErrorV1> {
    let mut found = None;
    for candidate in types {
        owner.unit()?;
        if candidate.source.id == id {
            if found.is_some() {
                return owner.reject(mismatch());
            }
            found = Some(candidate);
        }
    }
    match found {
        Some(value) => Ok(value),
        None => owner.reject(mismatch()),
    }
}

pub(in crate::semantic::render::typescript) fn qualified<'a>(
    tokens: &mut Tokens<'a>,
    namespace: &'a str,
    member: &'a str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(namespace, owner)?;
    tokens.syntax(".", owner)?;
    tokens.identifier(member, owner)
}

pub(in crate::semantic::render::typescript) fn child<'a>(
    tokens: &mut Tokens<'a>,
    id: TypeId,
    types: &'a [NativeType<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(find(id, types, owner)?.name, owner)
}

pub(in crate::semantic::render::typescript) fn tuple<'a>(
    tokens: &mut Tokens<'a>,
    children: &[TypeId],
    types: &'a [NativeType<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("readonly [", owner)?;
    for (index, id) in children.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        child(tokens, *id, types, owner)?;
    }
    tokens.syntax("]", owner)
}

pub(in crate::semantic::render::typescript) fn scalar<'a>(
    tokens: &mut Tokens<'a>,
    storage: &ScalarStorage,
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    super::scalar_image::emit(
        tokens,
        storage,
        &super::scalar_image::ScalarPorts {
            values: ports.values,
            standard: ports.standard,
        },
        owner,
    )
}

fn root<'a>(
    tokens: &mut Tokens<'a>,
    root: &RootPayload<'a>,
    types: &'a [NativeType<'a>],
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match root {
        RootPayload::Tuple(children) => {
            qualified(tokens, ports.values, "Tuple", owner)?;
            tokens.syntax("<", owner)?;
            tuple(tokens, children, types, owner)?;
        }
        RootPayload::Array { element, length } => {
            qualified(tokens, ports.standard, "FixedArray", owner)?;
            tokens.syntax("<", owner)?;
            child(tokens, *element, types, owner)?;
            tokens.syntax(",", owner)?;
            tokens.push(TypeScriptTokenV1::Unsigned(*length), owner)?;
            tokens.syntax("n", owner)?;
        }
        RootPayload::List(element) | RootPayload::Set(element) => {
            qualified(
                tokens,
                ports.standard,
                if matches!(root, RootPayload::List(_)) {
                    "List"
                } else {
                    "SetValue"
                },
                owner,
            )?;
            tokens.syntax("<", owner)?;
            child(tokens, *element, types, owner)?;
        }
        RootPayload::Map { key, value } => {
            qualified(tokens, ports.standard, "MapValue", owner)?;
            tokens.syntax("<", owner)?;
            child(tokens, *key, types, owner)?;
            tokens.syntax(",", owner)?;
            child(tokens, *value, types, owner)?;
        }
        RootPayload::Sum(sum) => {
            let (value, kind) = match sum {
                SumStorage::Option { value } => (*value, "option"),
                SumStorage::Nullable { value } => (*value, "nullable"),
                SumStorage::Presence { value } => (*value, "presence"),
                SumStorage::Result { value, error } => {
                    qualified(tokens, ports.standard, "ResultValue", owner)?;
                    tokens.syntax("<", owner)?;
                    child(tokens, *value, types, owner)?;
                    tokens.syntax(",", owner)?;
                    child(tokens, *error, types, owner)?;
                    return tokens.syntax(">", owner);
                }
                SumStorage::Outcome { .. } => return owner.reject(mismatch()),
            };
            qualified(tokens, ports.standard, "AbsenceValue", owner)?;
            tokens.syntax("<", owner)?;
            child(tokens, value, types, owner)?;
            tokens.syntax(",", owner)?;
            tokens.string(kind, owner)?;
        }
        // These need their own private nominal bridge or callable owner.
        RootPayload::Record { .. }
        | RootPayload::Newtype { .. }
        | RootPayload::Enum { .. }
        | RootPayload::Union { .. }
        | RootPayload::Callable(..) => return owner.reject(mismatch()),
    }
    tokens.syntax(">", owner)
}

/// The static block is the only code that can adopt or remove a nominal root.
/// A forged prototype cannot pass the private-field brand check.
fn nominal<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    super::nominal_image::runtime(
        tokens,
        ty.name,
        ty.wrapper,
        ports.runtime,
        ports.values,
        owner,
    )
}

pub(in crate::semantic::render::typescript) fn declarations<'a>(
    tokens: &mut Tokens<'a>,
    types: &'a [NativeType<'a>],
    ports: &NativeNamespaces<'a>,
    first_label: u32,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for (index, ty) in types.iter().enumerate() {
        owner.unit()?;
        let label = u32::try_from(index)
            .ok()
            .and_then(|index| first_label.checked_add(index));
        let Some(label) = label else {
            return owner.reject(RenderRejected {
                code: RenderRejectCode::Limit,
                issue: ValidationIssue::Limits,
                diagnostics: vec![],
            });
        };
        tokens.push(
            TypeScriptTokenV1::SpanStart {
                label,
                origin: ty.source.origin,
            },
            owner,
        )?;
        if matches!(
            ty.source.storage,
            StorageIr::Root(
                RootPayload::Record { .. }
                    | RootPayload::Newtype { .. }
                    | RootPayload::Enum { .. }
                    | RootPayload::Union { .. }
                    | RootPayload::Sum(SumStorage::Outcome { .. })
            )
        ) {
            nominal(tokens, ty, ports, owner)?;
            tokens.push(TypeScriptTokenV1::SpanEnd(label), owner)?;
            continue;
        }
        tokens.syntax("export type ", owner)?;
        tokens.identifier(ty.name, owner)?;
        tokens.syntax("=", owner)?;
        match &ty.source.storage {
            StorageIr::Scalar(value) => scalar(tokens, value, ports, owner)?,
            StorageIr::Root(value) => root(tokens, value, types, ports, owner)?,
            StorageIr::Range { integer } => {
                let ty = find(*integer, types, owner)?;
                let StorageIr::Scalar(storage) = &ty.source.storage else {
                    return owner.reject(mismatch());
                };
                let Some(kind) = super::scalar_image::integer_kind(storage) else {
                    return owner.reject(mismatch());
                };
                qualified(tokens, ports.standard, "Range", owner)?;
                tokens.syntax("<", owner)?;
                tokens.string(kind, owner)?;
                tokens.syntax(">", owner)?;
            }
            StorageIr::Codec { value, profile } => {
                qualified(tokens, ports.runtime, "CodecValueV1", owner)?;
                tokens.syntax("<", owner)?;
                let child = find(*value, types, owner)?;
                tokens.identifier(child.name, owner)?;
                codec_profile_argument(tokens, profile, owner)?;
                tokens.syntax(">", owner)?;
            }
            _ => return owner.reject(mismatch()),
        }
        tokens.syntax(";\n", owner)?;
        tokens.push(TypeScriptTokenV1::SpanEnd(label), owner)?;
    }
    Ok(())
}

/// Preserve the selected type-level codec profile in every generated TS type.
pub(in crate::semantic::render::typescript) fn codec_profile_argument<'a>(
    tokens: &mut Tokens<'a>,
    profile: &CodecProfile,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax(",", owner)?;
    tokens.string(
        match profile {
            CodecProfile::LegacyDeclV1 => "legacy-decl-v1",
            CodecProfile::CheckedLegacyV1 => "checked-legacy-v1",
            CodecProfile::PortableJsonV1 => "portable-json-v1",
        },
        owner,
    )
}
