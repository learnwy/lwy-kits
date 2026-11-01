//! Scalar workers call four actual selected primitive ports, never their outer Codec.
use super::super::{native_types::*, representation::*, tokens::Tokens};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

/// `definition` is the retained schema-specific GeneratedCodecDefinition; its
/// helpers include the independently selected four actual primitive bindings.
/// Non-scalar schemas are composed by their own typed worker planner.
pub(in crate::semantic::render::typescript) fn primitive_worker<'a>(
    tokens: &mut Tokens<'a>,
    binding: &'a str,
    definition: &'a str,
    primitive: &'a str,
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("const ", owner)?;
    tokens.identifier(binding, owner)?;
    tokens.syntax("=binder.codec(", owner)?;
    tokens.identifier(definition, owner)?;
    tokens.syntax(",(scope)=>{", owner)?;
    for method in ["encode", "decode", "toJson", "fromJson"] {
        owner.unit()?;
        tokens.syntax("const ", owner)?;
        tokens.identifier(method, owner)?;
        tokens.syntax("=scope.use(", owner)?;
        tokens.identifier(primitive, owner)?;
        tokens.syntax(".", owner)?;
        tokens.identifier(method, owner)?;
        tokens.syntax(");if(", owner)?;
        tokens.identifier(method, owner)?;
        tokens.syntax(".kind===\"err\")return ", owner)?;
        tokens.identifier(method, owner)?;
        tokens.syntax(";", owner)?;
    }
    tokens.syntax("return ", owner)?;
    qualified(tokens, ports.values, "ok", owner)?;
    tokens.syntax("({encode:(c,value,limits)=>encode.value(c,value,limits),decode:(c,bytes,limits)=>decode.value(c,bytes,limits),toJson:(c,value)=>toJson.value(c,value),fromJson:(c,value)=>fromJson.value(c,value)});});if(", owner)?;
    tokens.identifier(binding, owner)?;
    tokens.syntax(".kind===\"err\")return ", owner)?;
    tokens.identifier(binding, owner)?;
    tokens.syntax(";\n", owner)
}

/// Select a concrete Portable primitive with its exact scalar width/domain.
/// `primitives` comes from binder.codecPrimitives using the genuine Json owner.
pub(in crate::semantic::render::typescript) fn primitive<'a>(
    tokens: &mut Tokens<'a>,
    primitives: &'a str,
    ty: &NativeType<'a>,
    types: &'a [NativeType<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let StorageIr::Scalar(storage) = &ty.source.storage else {
        return owner.reject(mismatch());
    };
    let method = match storage {
        ScalarStorage::Boolean => "boolean",
        ScalarStorage::UnitToken => "unit",
        ScalarStorage::CheckedNumber(crate::semantic::graph::ScalarKind::Scalar) => "scalar",
        ScalarStorage::CheckedNumber(_) | ScalarStorage::CheckedBigInt(_) => "integer",
        ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words => "binary",
        ScalarStorage::DurationNanos => "duration",
        ScalarStorage::Utf8Root => "text",
        ScalarStorage::OctetRoot => "bytes",
        ScalarStorage::LimbRoot => "bigInt",
        ScalarStorage::DecimalRoot => "decimal",
        ScalarStorage::JsonRoot => "json",
        ScalarStorage::Uninhabited | ScalarStorage::RegexRoot => return owner.reject(mismatch()),
    };
    tokens.identifier(primitives, owner)?;
    tokens.syntax(".", owner)?;
    tokens.identifier(method, owner)?;
    tokens.syntax("(", owner)?;
    if let Some(kind) = super::super::family_source::integer_kind(storage) {
        tokens.string(kind, owner)?;
        tokens.syntax(",", owner)?;
    } else if matches!(
        storage,
        ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words
    ) {
        tokens.syntax(
            if matches!(storage, ScalarStorage::Binary32Bits) {
                "32,"
            } else {
                "64,"
            },
            owner,
        )?;
    }
    super::super::family_source::value_representation(tokens, ty.source.id, types, owner)?;
    tokens.syntax(")", owner)
}
