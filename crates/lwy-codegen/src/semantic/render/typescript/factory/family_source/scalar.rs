//! Scalar recipes are shared by graph and library owners, without synthetic IDs.
use super::super::super::{
    native_types::{NativeNamespaces, qualified},
    representation::ScalarStorage,
    scalar_image::{integer_kind, primitive_method},
    text::TypeScriptTokenV1 as T,
    tokens::Tokens,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

pub(in crate::semantic::render::typescript) fn profile_name<'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("profile.types[", owner)?;
    tokens.string(name, owner)?;
    tokens.syntax("]", owner)
}
pub(in crate::semantic::render::typescript) fn profile<'a>(
    tokens: &mut Tokens<'a>,
    storage: &ScalarStorage,
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let definition = match storage {
        ScalarStorage::Binary32Bits | ScalarStorage::Binary64Words => Some("BinaryDefinitionV1"),
        ScalarStorage::LimbRoot => Some("BigIntDefinitionV1"),
        ScalarStorage::DecimalRoot => Some("DecimalDefinitionV1"),
        ScalarStorage::RegexRoot => Some("RegexDefinitionV1"),
        ScalarStorage::JsonRoot => Some("JsonDefinitionV1"),
        _ => None,
    };
    if let Some(definition) = definition {
        if matches!(storage, ScalarStorage::RegexRoot) {
            tokens.syntax("{readonly type:", owner)?;
            qualified(tokens, ports.values, "TypeRef", owner)?;
            tokens.syntax(";readonly definition:", owner)?;
        }
        qualified(tokens, ports.runtime, definition, owner)?;
        if matches!(storage, ScalarStorage::RegexRoot) {
            tokens.syntax("}", owner)?;
        }
        if matches!(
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
    } else {
        qualified(tokens, ports.values, "TypeRef", owner)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn source_type<'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    storage: &ScalarStorage,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    profile_name(tokens, name, owner)?;
    match storage {
        ScalarStorage::Binary32Bits
        | ScalarStorage::Binary64Words
        | ScalarStorage::LimbRoot
        | ScalarStorage::DecimalRoot
        | ScalarStorage::RegexRoot => tokens.syntax(".type", owner),
        ScalarStorage::JsonRoot => tokens.syntax(".types.json", owner),
        _ => Ok(()),
    }
}
pub(in crate::semantic::render::typescript) fn select<'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    storage: &ScalarStorage,
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if matches!(storage, ScalarStorage::RegexRoot) {
        tokens.syntax("(()=>{const selectedRegex=binder.regex(", owner)?;
        profile_name(tokens, name, owner)?;
        tokens.syntax(".definition);if(selectedRegex.kind===\"err\")return selectedRegex;const storedRegex=selectedRegex.value.stored(", owner)?;
        source_type(tokens, name, storage, owner)?;
        tokens.syntax(
            ");if(storedRegex.kind===\"err\")return storedRegex;return ",
            owner,
        )?;
        qualified(tokens, ports.values, "ok", owner)?;
        return tokens.syntax(
            "({...selectedRegex.value,storedRepresentation:storedRegex.value});})()",
            owner,
        );
    }
    tokens.syntax("binder.", owner)?;
    tokens.identifier(primitive_method(storage), owner)?;
    tokens.syntax("(", owner)?;
    if let Some(kind) = integer_kind(storage) {
        tokens.syntax("{kind:", owner)?;
        tokens.string(kind, owner)?;
        tokens.syntax(",type:", owner)?;
        profile_name(tokens, name, owner)?;
        tokens.syntax("}", owner)?;
    } else {
        profile_name(tokens, name, owner)?;
    }
    tokens.syntax(")", owner)
}
pub(in crate::semantic::render::typescript) fn method_type<'a>(
    tokens: &mut Tokens<'a>,
    storage: &ScalarStorage,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(primitive_method(storage), owner)?;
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
    Ok(())
}
