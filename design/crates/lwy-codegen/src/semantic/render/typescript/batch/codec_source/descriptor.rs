//! Shared schema values cross the TypeScript sink as escaped typed data.
use super::super::super::{
    native_types::{NativeNamespaces, qualified},
    text::TypeScriptTokenV1 as T,
    tokens::Tokens,
};
use crate::semantic::{
    codec_plan::*, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(in crate::semantic::render::typescript) fn identity<'a>(
    tokens: &mut Tokens<'a>,
    value: &'a CodecIdentity,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("{", owner)?;
    for (index, (key, text)) in [
        ("edition", value.edition.as_str()),
        ("package", value.package.as_str()),
        ("module", value.module.as_str()),
        ("rootType", value.root_type.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.identifier(key, owner)?;
        tokens.syntax(":", owner)?;
        tokens.string(text, owner)?;
    }
    tokens.syntax(",profile:", owner)?;
    tokens.string(
        match value.profile {
            crate::semantic::graph::CodecProfile::LegacyDeclV1 => "legacy-decl-v1",
            crate::semantic::graph::CodecProfile::CheckedLegacyV1 => "checked-legacy-v1",
            crate::semantic::graph::CodecProfile::PortableJsonV1 => "portable-json-v1",
        },
        owner,
    )?;
    tokens.syntax(",schemaVersion:", owner)?;
    tokens.push(T::Unsigned(u64::from(value.schema_version)), owner)?;
    tokens.syntax("}", owner)
}
fn reference<'a>(
    tokens: &mut Tokens<'a>,
    value: SchemaId,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.push(T::Unsigned(u64::from(value.0)), owner)
}
fn field_list<'a>(
    tokens: &mut Tokens<'a>,
    fields: &'a [SchemaField],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("[", owner)?;
    for (index, field) in fields.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.syntax("{wireName:", owner)?;
        tokens.string(&field.wire_name, owner)?;
        tokens.syntax(",child:", owner)?;
        reference(tokens, field.child, owner)?;
        tokens.syntax(",presence:", owner)?;
        tokens.string(
            match field.presence {
                FieldPresence::Required => "required",
                FieldPresence::Optional => "optional",
            },
            owner,
        )?;
        tokens.syntax("}", owner)?;
    }
    tokens.syntax("]", owner)
}
fn kind<'a>(
    tokens: &mut Tokens<'a>,
    value: &'static str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("{kind:", owner)?;
    tokens.string(value, owner)
}
fn node<'a>(
    tokens: &mut Tokens<'a>,
    node: &'a SchemaNode,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match node {
        SchemaNode::Scalar(value) => {
            kind(tokens, "scalar", owner)?;
            tokens.syntax(",scalar:", owner)?;
            tokens.string(scalar_name(*value), owner)?;
        }
        SchemaNode::Never => kind(tokens, "never", owner)?,
        SchemaNode::Tuple(elements) => {
            kind(tokens, "tuple", owner)?;
            tokens.syntax(",elements:[", owner)?;
            for (index, element) in elements.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                reference(tokens, *element, owner)?;
            }
            tokens.syntax("]", owner)?;
        }
        SchemaNode::Array { element, length } => {
            kind(tokens, "array", owner)?;
            tokens.syntax(",element:", owner)?;
            reference(tokens, *element, owner)?;
            tokens.syntax(",length:", owner)?;
            if let Some(length) = length {
                tokens.push(T::Unsigned(*length), owner)?;
                tokens.syntax("n", owner)?;
            } else {
                tokens.syntax("undefined", owner)?;
            }
        }
        SchemaNode::Map {
            key,
            value,
            representation,
        } => {
            kind(tokens, "map", owner)?;
            tokens.syntax(",key:", owner)?;
            reference(tokens, *key, owner)?;
            tokens.syntax(",value:", owner)?;
            reference(tokens, *value, owner)?;
            tokens.syntax(",representation:", owner)?;
            tokens.string(
                match representation {
                    MapRepresentation::StringObject => "string_object",
                    MapRepresentation::EntryArray => "entry_array",
                },
                owner,
            )?;
        }
        SchemaNode::Set(element)
        | SchemaNode::Option(element)
        | SchemaNode::Nullable(element)
        | SchemaNode::Presence(element) => {
            kind(
                tokens,
                match node {
                    SchemaNode::Set(_) => "set",
                    SchemaNode::Option(_) => "option",
                    SchemaNode::Nullable(_) => "nullable",
                    _ => "presence",
                },
                owner,
            )?;
            tokens.syntax(",element:", owner)?;
            reference(tokens, *element, owner)?;
        }
        SchemaNode::Record { name, fields } => {
            kind(tokens, "record", owner)?;
            tokens.syntax(",name:", owner)?;
            tokens.string(name, owner)?;
            tokens.syntax(",fields:", owner)?;
            field_list(tokens, fields, owner)?;
        }
        SchemaNode::Enum { name, wire_values } => {
            kind(tokens, "enum", owner)?;
            tokens.syntax(",name:", owner)?;
            tokens.string(name, owner)?;
            tokens.syntax(",wireValues:[", owner)?;
            for (index, value) in wire_values.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                tokens.string(value, owner)?;
            }
            tokens.syntax("]", owner)?;
        }
        SchemaNode::Union { name, tag, cases } => {
            kind(tokens, "union", owner)?;
            tokens.syntax(",name:", owner)?;
            tokens.string(name, owner)?;
            tokens.syntax(",tag:", owner)?;
            tokens.string(tag, owner)?;
            tokens.syntax(",cases:[", owner)?;
            for (index, case) in cases.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                tokens.syntax("{tag:", owner)?;
                tokens.string(&case.tag, owner)?;
                tokens.syntax(",payload:", owner)?;
                field_list(tokens, &case.payload, owner)?;
                tokens.syntax("}", owner)?;
            }
            tokens.syntax("]", owner)?;
        }
        SchemaNode::Result { ok, error } | SchemaNode::Outcome { success: ok, error } => {
            kind(
                tokens,
                if matches!(node, SchemaNode::Result { .. }) {
                    "result"
                } else {
                    "outcome"
                },
                owner,
            )?;
            tokens.syntax(
                if matches!(node, SchemaNode::Result { .. }) {
                    ",ok:"
                } else {
                    ",success:"
                },
                owner,
            )?;
            reference(tokens, *ok, owner)?;
            tokens.syntax(",error:", owner)?;
            reference(tokens, *error, owner)?;
        }
        SchemaNode::Newtype { name, underlying } => {
            kind(tokens, "newtype", owner)?;
            tokens.syntax(",name:", owner)?;
            tokens.string(name, owner)?;
            tokens.syntax(",underlying:", owner)?;
            reference(tokens, *underlying, owner)?;
        }
    }
    tokens.syntax("}", owner)
}
pub(in crate::semantic::render::typescript) fn descriptor<'a>(
    tokens: &mut Tokens<'a>,
    value: &'a SchemaDescriptor,
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("{root:", owner)?;
    reference(tokens, value.root, owner)?;
    tokens.syntax(",definitions:new Map<number,", owner)?;
    qualified(tokens, ports.standard, "SchemaNode", owner)?;
    tokens.syntax(">([", owner)?;
    for (index, (id, value)) in value.definitions.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.syntax("[", owner)?;
        reference(tokens, *id, owner)?;
        tokens.syntax(",", owner)?;
        node(tokens, value, owner)?;
        tokens.syntax("]", owner)?;
    }
    tokens.syntax("])}", owner)
}
fn scalar_name(value: crate::semantic::graph::ScalarKind) -> &'static str {
    use crate::semantic::graph::ScalarKind::*;
    match value {
        Bool => "Bool",
        Unit => "Unit",
        Never => "Never",
        Int8 => "Int8",
        Int16 => "Int16",
        Int32 => "Int32",
        Int64 => "Int64",
        UInt8 => "UInt8",
        UInt16 => "UInt16",
        UInt32 => "UInt32",
        UInt64 => "UInt64",
        Float32 => "Float32",
        Float64 => "Float64",
        BigInt => "BigInt",
        Decimal => "Decimal",
        Scalar => "Scalar",
        String => "String",
        Bytes => "Bytes",
        Regex => "Regex",
        Duration => "Duration",
        Json => "Json",
    }
}
