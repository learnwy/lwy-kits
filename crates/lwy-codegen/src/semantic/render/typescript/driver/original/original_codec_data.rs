//! TypeScript data bridge for an independently held original Codec selection.
use crate::semantic::render::typescript::{
    codec_source,
    native_types::NativeNamespaces,
    text::{
        TypeScriptDeclarationV1, TypeScriptTokenV1, emit_typescript_declaration_text_with_work_v1,
    },
    tokens::Tokens,
};
use crate::semantic::{
    graph::{OriginId, Revision, TypeId},
    render_control::SourceTypeRenderErrorV1,
    target_resource::{CodecProjectionV1, SourceTargetWorkV1},
};

/// Original data supplied by its checked/compiled host owner, not a source issuer.
pub struct OriginalCodecDataInputV1<'a> {
    /// Original independently planned projection.
    pub projection: &'a CodecProjectionV1,
    /// Canonical complete original projection bytes.
    pub projection_key: &'a [u8],
    /// Canonical original family requirements.
    pub family_key: &'a [u8],
    /// Seven canonical original entry requirements.
    pub association_keys: &'a [Vec<u8>; 7],
    /// Actual selected factory-link revision.
    pub factory_contract: &'a Revision,
    /// Graph-local selected Codec value type.
    pub codec_graph: TypeId,
    /// Original selected value operation origin.
    pub origin: OriginId,
}

fn bytes<'a>(
    tokens: &mut Tokens<'a>,
    bytes: &[u8],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("new Uint8Array([", owner)?;
    for (index, byte) in bytes.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.push(TypeScriptTokenV1::Unsigned(u64::from(*byte)), owner)?;
    }
    tokens.syntax("])", owner)
}

/// Emit data from the original owner's values; the returned bytes grant no authority.
/// The compiled host must independently supply its original Store/profile values,
/// retain an expectation before candidate admission, and bind actual loaded code.
pub fn render_typescript_original_codec_data_with_work_v1(
    input: &OriginalCodecDataInputV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
    let mut tokens = Tokens::new();
    let p = input.projection;
    tokens.syntax("import type * as LwyRuntime from \"@learnwy/app-core/runtime\";\nimport type * as LwyStandard from \"@learnwy/app-core/std\";\n", owner)?;
    tokens.syntax("export function originalCodecData(profile:LwyRuntime.CodecProgramProfileV1):LwyRuntime.CodecContractV1{return {factoryContract:{component:", owner)?;
    tokens.string(&input.factory_contract.component, owner)?;
    tokens.syntax(",major:", owner)?;
    tokens.push(
        TypeScriptTokenV1::Unsigned(u64::from(input.factory_contract.major)),
        owner,
    )?;
    tokens.syntax(",minor:", owner)?;
    tokens.push(
        TypeScriptTokenV1::Unsigned(u64::from(input.factory_contract.minor)),
        owner,
    )?;
    tokens.syntax(",patch:", owner)?;
    tokens.push(
        TypeScriptTokenV1::Unsigned(u64::from(input.factory_contract.patch)),
        owner,
    )?;
    tokens.syntax(",content:", owner)?;
    tokens.string(&input.factory_contract.content.0, owner)?;
    tokens.syntax("},stores:profile.stores,metadata:{identity:", owner)?;
    codec_source::identity(&mut tokens, &p.identity, owner)?;
    tokens.syntax(",descriptor:", owner)?;
    codec_source::descriptor(
        &mut tokens,
        &p.descriptor,
        &NativeNamespaces {
            runtime: "LwyRuntime",
            values: "LwyValues",
            standard: "LwyStandard",
        },
        owner,
    )?;
    tokens.syntax(",declaration:profile.declaration,maximumNodes:", owner)?;
    tokens.push(
        TypeScriptTokenV1::Unsigned(p.descriptor.definitions.len() as u64),
        owner,
    )?;
    tokens.syntax(
        ",helperNames:profile.helperNames,requiredHelpers:profile.requiredHelpers},payloadGraph:",
        owner,
    )?;
    tokens.push(TypeScriptTokenV1::Unsigned(u64::from(p.root.0)), owner)?;
    tokens.syntax(",codecGraph:", owner)?;
    tokens.push(
        TypeScriptTokenV1::Unsigned(u64::from(input.codec_graph.0)),
        owner,
    )?;
    tokens.syntax(",requestIndex:", owner)?;
    tokens.push(
        TypeScriptTokenV1::Unsigned(u64::from(p.request_index)),
        owner,
    )?;
    tokens.syntax(",projection:", owner)?;
    bytes(&mut tokens, input.projection_key, owner)?;
    tokens.syntax(",family:", owner)?;
    bytes(&mut tokens, input.family_key, owner)?;
    tokens.syntax(",associations:[", owner)?;
    for (index, key) in input.association_keys.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        bytes(&mut tokens, key, owner)?;
    }
    tokens.syntax("]};}\n", owner)?;
    let tokens = tokens.finish();
    Ok(emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin: input.origin,
        }],
        owner,
    )?
    .bytes)
}
