//! Concrete private storage declarations retain typed children and exact widths.
use super::super::super::{names::GraphName, representation::*, text::*, tokens::Tokens};
use super::model::*;
use crate::semantic::{graph::*, render_control::SourceTypeRenderErrorV1, validate::*};
use TypeScriptKeywordV1 as K;
use TypeScriptPunctuationV1 as P;
use TypeScriptTokenV1 as T;
pub(in crate::semantic::render::typescript) fn missing() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Kind,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn graph_name<'r, 'a>(
    id: TypeId,
    names: &'a [GraphName],
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<&'a str, SourceTypeRenderErrorV1> {
    let mut found = None;
    for name in names {
        owner.unit()?;
        if name.id == id {
            if found.is_some() {
                return owner.reject(missing());
            }
            found = Some(name.local.as_str());
        }
    }
    match found {
        Some(name) => Ok(name),
        None => owner.reject(missing()),
    }
}
pub(in crate::semantic::render::typescript) fn field<'r, 'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    ty: TypeId,
    optional: bool,
    names: &'a [GraphName],
    ports: &StorageNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.extend(
        [
            T::Keyword(K::Readonly),
            T::Punctuation(P::Space),
            T::StringLiteral(name),
            T::Punctuation(P::Colon),
        ],
        owner,
    )?;
    if optional {
        tokens.extend(
            [T::Identifier(ports.presence), T::Punctuation(P::OpenAngle)],
            owner,
        )?;
    }
    tokens.push(T::Identifier(graph_name(ty, names, owner)?), owner)?;
    if optional {
        tokens.push(T::Punctuation(P::CloseAngle), owner)?;
    }
    tokens.push(T::Punctuation(P::Semicolon), owner)
}
pub(in crate::semantic::render::typescript) fn child<'r, 'a>(
    tokens: &mut Tokens<'a>,
    ty: TypeId,
    names: &'a [GraphName],
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.push(T::Identifier(graph_name(ty, names, owner)?), owner)
}
pub(in crate::semantic::render::typescript) fn tuple<'r, 'a>(
    tokens: &mut Tokens<'a>,
    children: &[TypeId],
    names: &'a [GraphName],
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.extend(
        [
            T::Keyword(K::Readonly),
            T::Punctuation(P::Space),
            T::Punctuation(P::OpenBracket),
        ],
        owner,
    )?;
    for (index, ty) in children.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.push(T::Punctuation(P::Comma), owner)?;
        }
        child(tokens, *ty, names, owner)?;
    }
    tokens.push(T::Punctuation(P::CloseBracket), owner)
}
pub(in crate::semantic::render::typescript) fn sum<'r, 'a>(
    tokens: &mut Tokens<'a>,
    sum: &SumStorage,
    names: &'a [GraphName],
    ports: &StorageNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let (empty, full, value, error) = match *sum {
        SumStorage::Option { value } => ("none", "some", value, None),
        SumStorage::Nullable { value } => ("null", "value", value, None),
        SumStorage::Presence { value } => ("absent", "present", value, None),
        SumStorage::Result { value, error } => ("err", "ok", value, Some(error)),
        SumStorage::Outcome { value, error } => ("failure", "success", value, Some(error)),
    };
    tokens.extend(
        [
            T::Punctuation(P::OpenBrace),
            T::Keyword(K::Readonly),
            T::Punctuation(P::Space),
            T::Identifier("kind"),
            T::Punctuation(P::Colon),
            T::StringLiteral(empty),
            T::Punctuation(P::Semicolon),
        ],
        owner,
    )?;
    if let Some(error) = error {
        field(tokens, "error", error, false, names, ports, owner)?;
    }
    tokens.extend(
        [
            T::Punctuation(P::CloseBrace),
            T::Punctuation(P::Union),
            T::Punctuation(P::OpenBrace),
            T::Keyword(K::Readonly),
            T::Punctuation(P::Space),
            T::Identifier("kind"),
            T::Punctuation(P::Colon),
            T::StringLiteral(full),
            T::Punctuation(P::Semicolon),
        ],
        owner,
    )?;
    field(tokens, "value", value, false, names, ports, owner)?;
    tokens.push(T::Punctuation(P::CloseBrace), owner)?;
    if matches!(sum, SumStorage::Outcome { .. }) {
        for kind in ["denied", "cancelled", "deadline", "unavailable"] {
            tokens.extend(
                [
                    T::Punctuation(P::Union),
                    T::Punctuation(P::OpenBrace),
                    T::Keyword(K::Readonly),
                    T::Punctuation(P::Space),
                    T::Identifier("kind"),
                    T::Punctuation(P::Colon),
                    T::StringLiteral(kind),
                    T::Punctuation(P::CloseBrace),
                ],
                owner,
            )?;
        }
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn payload<'r, 'a>(
    tokens: &mut Tokens<'a>,
    payload: &RootPayload<'a>,
    names: &'a [GraphName],
    ports: &StorageNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match payload {
        RootPayload::Tuple(values) => tuple(tokens, values, names, owner),
        RootPayload::Array { element, length } => {
            tokens.extend(
                [
                    T::Punctuation(P::OpenBrace),
                    T::Keyword(K::Readonly),
                    T::Punctuation(P::Space),
                    T::Identifier("length"),
                    T::Punctuation(P::Colon),
                    T::Unsigned(*length),
                    T::Punctuation(P::Semicolon),
                ],
                owner,
            )?;
            // A zero array stores no element, including when T is Never.
            if *length != 0 {
                field(tokens, "element", *element, false, names, ports, owner)?;
            }
            tokens.push(T::Punctuation(P::CloseBrace), owner)
        }
        RootPayload::List(element) | RootPayload::Set(element) => {
            tuple(tokens, &[*element], names, owner)
        }
        RootPayload::Map { key, value } => tuple(tokens, &[*key, *value], names, owner),
        RootPayload::Sum(value) => sum(tokens, value, names, ports, owner),
        RootPayload::Record { fields, .. } => {
            tokens.push(T::Punctuation(P::OpenBrace), owner)?;
            for f in *fields {
                owner.unit()?;
                field(tokens, &f.name, f.ty, f.optional, names, ports, owner)?;
            }
            tokens.push(T::Punctuation(P::CloseBrace), owner)
        }
        RootPayload::Enum { cases, .. } => {
            if cases.is_empty() {
                tokens.push(T::Keyword(K::Never), owner)?;
            }
            for (index, case) in cases.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.push(T::Punctuation(P::Union), owner)?;
                }
                tokens.push(T::StringLiteral(&case.name), owner)?;
            }
            Ok(())
        }
        RootPayload::Union { cases, .. } => {
            if cases.is_empty() {
                tokens.push(T::Keyword(K::Never), owner)?;
            }
            for (index, case) in cases.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.push(T::Punctuation(P::Union), owner)?;
                }
                tokens.extend(
                    [
                        T::Punctuation(P::OpenBrace),
                        T::Keyword(K::Readonly),
                        T::Punctuation(P::Space),
                        T::Identifier("kind"),
                        T::Punctuation(P::Colon),
                        T::StringLiteral(&case.name),
                        T::Punctuation(P::Semicolon),
                    ],
                    owner,
                )?;
                for f in &case.fields {
                    owner.unit()?;
                    field(tokens, &f.name, f.ty, f.optional, names, ports, owner)?;
                }
                tokens.push(T::Punctuation(P::CloseBrace), owner)?;
            }
            Ok(())
        }
        RootPayload::Newtype { underlying, .. } => child(tokens, *underlying, names, owner),
        RootPayload::Callable(callable) => {
            // The private witness records the fully concrete source signature;
            // an owning runtime frame binds its actual entry/environment later.
            tokens.push(T::Punctuation(P::OpenBrace), owner)?;
            tokens.extend(
                [
                    T::Keyword(K::Readonly),
                    T::Punctuation(P::Space),
                    T::Identifier("parameters"),
                    T::Punctuation(P::Colon),
                    T::Keyword(K::Readonly),
                    T::Punctuation(P::Space),
                    T::Punctuation(P::OpenBracket),
                ],
                owner,
            )?;
            for (index, parameter) in callable.parameters.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.push(T::Punctuation(P::Comma), owner)?;
                }
                child(tokens, parameter.ty, names, owner)?;
            }
            tokens.extend(
                [
                    T::Punctuation(P::CloseBracket),
                    T::Punctuation(P::Semicolon),
                ],
                owner,
            )?;
            field(
                tokens,
                "result",
                callable.returns,
                false,
                names,
                ports,
                owner,
            )?;
            tokens.push(T::Punctuation(P::CloseBrace), owner)
        }
    }
}
