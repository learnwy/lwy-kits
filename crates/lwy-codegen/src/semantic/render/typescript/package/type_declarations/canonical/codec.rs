//! Codec support owners live only in the current canonical binding run.
use super::*;
pub(super) fn owner<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("const lwyCodecSupport=", owner)?;
    tokens.push(
        TypeScriptTokenV1::CodecCall {
            namespace: input.namespaces.runtime,
            entry: None,
            export: crate::semantic::target_resource::CodecRuntimeSignatureV1::Support,
        },
        owner,
    )?;
    tokens.syntax(
        "binder,codecLimits);if(lwyCodecSupport.kind===\"err\")return lwyCodecSupport;",
        owner,
    )?;

    Ok(())
}
pub(super) fn mapping<'a>(
    tokens: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("const codecSupport:Record<string,", owner)?;
    qualified(
        tokens,
        input.namespaces.runtime,
        "CodecSupportBindingsV1",
        owner,
    )?;
    tokens.syntax(">={};", owner)?;
    for ty in input.types {
        owner.unit()?;
        if !matches!(
            ty.source.storage,
            crate::semantic::render::typescript::representation::StorageIr::Codec { .. }
        ) {
            continue;
        }
        tokens.syntax("codecSupport[", owner)?;
        tokens.string(ty.name, owner)?;
        tokens.syntax("]=lwyCodecSupport.value;", owner)?;
    }

    Ok(())
}
