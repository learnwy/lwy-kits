//! Concrete private storage declarations retain typed children and exact widths.
use super::super::super::{names::GraphName, representation::*, text::*, tokens::Tokens};
use super::{model::*, payload::*};
use crate::semantic::render_control::SourceTypeRenderErrorV1;
use TypeScriptKeywordV1 as K;
use TypeScriptPunctuationV1 as P;
use TypeScriptTokenV1 as T;
/// Only type-level syntax is produced here. Storage/runtime implementation ports
/// remain selected imports; this private stage cannot publish renderer output.
pub(in crate::semantic::render::typescript) fn declaration_tokens<'r, 'a>(
    ir: &TypeIr<'a>,
    local: &'a str,
    names: &'a [GraphName],
    ports: &StorageNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<T<'a>>, SourceTypeRenderErrorV1> {
    let mut tokens = Tokens::new();
    if let StorageIr::Scalar(storage) = &ir.storage {
        tokens.syntax("export type ", owner)?;
        tokens.identifier(local, owner)?;
        tokens.syntax("=", owner)?;
        super::super::super::scalar_image::emit(&mut tokens, storage, &ports.scalars, owner)?;
        tokens.syntax(";\n", owner)?;
        return Ok(tokens.finish());
    }
    super::super::super::nominal_image::ambient_header(&mut tokens, local, owner)?;
    match &ir.storage {
        StorageIr::Root(body) => {
            tokens.extend(
                [T::Identifier(ports.root), T::Punctuation(P::OpenAngle)],
                owner,
            )?;
            payload(&mut tokens, body, names, ports, owner)?;
            tokens.push(T::Punctuation(P::CloseAngle), owner)?;
        }
        StorageIr::OwnedSum(body) => {
            tokens.extend(
                [T::Identifier(ports.owned), T::Punctuation(P::OpenAngle)],
                owner,
            )?;
            sum(&mut tokens, body, names, ports, owner)?;
            tokens.push(T::Punctuation(P::CloseAngle), owner)?;
        }
        StorageIr::Range { .. } => {
            // Exact unsigned64 wire components are bigint in every specialization.
            tokens.extend(
                [
                    T::Keyword(K::Readonly),
                    T::Punctuation(P::Space),
                    T::Punctuation(P::OpenBracket),
                    T::Keyword(K::BigInt),
                    T::Punctuation(P::Comma),
                    T::Keyword(K::BigInt),
                    T::Punctuation(P::Comma),
                    T::Keyword(K::BigInt),
                    T::Punctuation(P::Comma),
                    T::Keyword(K::Boolean),
                    T::Punctuation(P::CloseBracket),
                ],
                owner,
            )?;
        }
        StorageIr::Scalar(_) => unreachable!("scalar aliases returned before class storage"),
        StorageIr::Affine { storage, .. } => {
            tokens.extend(
                [T::Identifier(ports.owned), T::Punctuation(P::OpenAngle)],
                owner,
            )?;
            match storage {
                AffineStorage::Task { value, error } => {
                    tuple(&mut tokens, &[*value, *error], names, owner)?
                }
                AffineStorage::Stream { element, error } => {
                    tuple(&mut tokens, &[*element, *error], names, owner)?
                }
                AffineStorage::Resource => tokens.push(T::StringLiteral(local), owner)?,
            }
            tokens.push(T::Punctuation(P::CloseAngle), owner)?;
        }
        StorageIr::RuntimeToken { resource, .. } => {
            tokens.extend(
                [T::Identifier(ports.token), T::Punctuation(P::OpenAngle)],
                owner,
            )?;
            if let Some(resource) = resource {
                child(&mut tokens, *resource, names, owner)?;
            } else {
                tokens.push(T::StringLiteral(local), owner)?;
            }
            tokens.push(T::Punctuation(P::CloseAngle), owner)?;
        }
        StorageIr::Codec { value, .. } => child(&mut tokens, *value, names, owner)?,
        StorageIr::Opaque { arguments, .. } => {
            tokens.extend(
                [T::Identifier(ports.root), T::Punctuation(P::OpenAngle)],
                owner,
            )?;
            tuple(&mut tokens, arguments, names, owner)?;
            tokens.push(T::Punctuation(P::CloseAngle), owner)?;
        }
    }
    tokens.extend(
        [
            T::Punctuation(P::Semicolon),
            T::Punctuation(P::CloseBrace),
            T::Punctuation(P::Line),
        ],
        owner,
    )?;
    owner.poll()?;
    Ok(tokens.finish())
}
