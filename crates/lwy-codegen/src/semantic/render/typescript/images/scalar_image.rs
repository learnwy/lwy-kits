//! Scalar declarations share the actual APP family image on every renderer route.
use super::super::work::EmissionWork;
use super::representation::ScalarStorage;
use super::text::TypeScriptTokenV1 as T;
use super::tokens::Tokens;
use crate::semantic::{graph::ScalarKind, render_control::SourceTypeRenderErrorV1, validate::*};

pub(in crate::semantic::render::typescript) struct ScalarPorts<'a> {
    pub values: &'a str,
    pub standard: &'a str,
}

pub(in crate::semantic::render::typescript) fn integer_kind(
    storage: &ScalarStorage,
) -> Option<&'static str> {
    let (ScalarStorage::CheckedNumber(kind) | ScalarStorage::CheckedBigInt(kind)) = storage else {
        return None;
    };
    Some(match kind {
        ScalarKind::Int8 => "Int8",
        ScalarKind::Int16 => "Int16",
        ScalarKind::Int32 => "Int32",
        ScalarKind::Int64 => "Int64",
        ScalarKind::UInt8 => "UInt8",
        ScalarKind::UInt16 => "UInt16",
        ScalarKind::UInt32 => "UInt32",
        ScalarKind::UInt64 => "UInt64",
        _ => return None,
    })
}
pub(in crate::semantic::render::typescript) fn primitive_method(
    storage: &ScalarStorage,
) -> &'static str {
    match storage {
        ScalarStorage::Boolean => "boolean",
        ScalarStorage::UnitToken => "unit",
        ScalarStorage::CheckedNumber(ScalarKind::Scalar) => "scalar",
        ScalarStorage::CheckedNumber(_) | ScalarStorage::CheckedBigInt(_) => "integer",
        ScalarStorage::DurationNanos => "duration",
        ScalarStorage::Utf8Root => "text",
        ScalarStorage::OctetRoot => "bytes",
        ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words => "binary",
        ScalarStorage::LimbRoot => "bigInt",
        ScalarStorage::DecimalRoot => "decimal",
        ScalarStorage::RegexRoot => "regex",
        ScalarStorage::JsonRoot => "json",
        ScalarStorage::Uninhabited => "never",
    }
}

fn named<'r, 'a>(
    tokens: &mut Tokens<'a>,
    namespace: &'a str,
    member: &'a str,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(namespace, owner)?;
    tokens.syntax(".", owner)?;
    tokens.identifier(member, owner)
}
fn mismatch() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Kind,
        diagnostics: vec![],
    }
}

pub(in crate::semantic::render::typescript) fn emit<'r, 'a>(
    tokens: &mut Tokens<'a>,
    storage: &ScalarStorage,
    ports: &ScalarPorts<'a>,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match storage {
        ScalarStorage::Boolean => tokens.syntax("boolean", owner),
        ScalarStorage::Uninhabited => tokens.syntax("never", owner),
        ScalarStorage::UnitToken => named(tokens, ports.values, "Unit", owner),
        ScalarStorage::DurationNanos => named(tokens, ports.values, "Duration", owner),
        ScalarStorage::CheckedNumber(ScalarKind::Scalar) => {
            named(tokens, ports.values, "Scalar", owner)
        }
        ScalarStorage::CheckedNumber(kind) | ScalarStorage::CheckedBigInt(kind) => {
            let name = match kind {
                ScalarKind::Int8 => "Int8",
                ScalarKind::Int16 => "Int16",
                ScalarKind::Int32 => "Int32",
                ScalarKind::Int64 => "Int64",
                ScalarKind::UInt8 => "UInt8",
                ScalarKind::UInt16 => "UInt16",
                ScalarKind::UInt32 => "UInt32",
                ScalarKind::UInt64 => "UInt64",
                _ => return owner.reject(mismatch()),
            };
            named(tokens, ports.values, "Integer", owner)?;
            tokens.syntax("<", owner)?;
            tokens.string(name, owner)?;
            tokens.syntax(">", owner)
        }
        ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words => {
            named(tokens, ports.standard, "Binary", owner)?;
            tokens.syntax("<", owner)?;
            tokens.push(
                T::Unsigned(if matches!(storage, ScalarStorage::Binary32Bits) {
                    32
                } else {
                    64
                }),
                owner,
            )?;
            tokens.syntax(">", owner)
        }
        storage => named(
            tokens,
            ports.standard,
            match storage {
                ScalarStorage::LimbRoot => "BigIntValue",
                ScalarStorage::DecimalRoot => "Decimal",
                ScalarStorage::Utf8Root => "Text",
                ScalarStorage::OctetRoot => "Bytes",
                ScalarStorage::RegexRoot => "Regex",
                ScalarStorage::JsonRoot => "Json",
                _ => return owner.reject(mismatch()),
            },
            owner,
        ),
    }
}
