//! Bind each selected operation to its admitted owner and real generated code entry.
use super::*;
use crate::semantic::graph::TypeId;
use crate::semantic::render::typescript::{codec_source, native_types};

pub(in crate::semantic::render::typescript::factory::factory_source) struct HelperSelection {
    pub(in crate::semantic::render::typescript::factory::factory_source) ty: TypeId,
    pub(in crate::semantic::render::typescript::factory::factory_source) request_index: usize,
    pub(in crate::semantic::render::typescript::factory::factory_source) role: ValueOperationRoleV1,
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn helper<'a, 'f: 'a>(
    tokens: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    entry: &LeafFactoryEntry<'a, 'f>,
    selection: HelperSelection,
    entry_index: u32,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let HelperSelection {
        ty,
        request_index,
        role,
    } = selection;
    let FactoryEntryBasis::CodecOperation(_, identity) = entry.basis else {
        return owner.reject(rejected(E::ProjectionMismatch));
    };
    let family = native_types::find(ty, input.families.types, owner)?;
    let Ok(index) = u64::try_from(request_index) else {
        return owner.reject(rejected(E::Limit));
    };
    tokens.syntax(";const selectedCodec=", owner)?;
    tokens.identifier(family.binding, owner)?;
    tokens.syntax(".value.resolve(", owner)?;
    codec_source::identity(tokens, identity, owner)?;
    tokens.syntax(",", owner)?;
    tokens.push(TypeScriptTokenV1::Unsigned(index), owner)?;
    tokens.syntax(
        ");if(selectedCodec.kind===\"err\")return selectedCodec",
        owner,
    )?;
    let name = match role {
        ValueOperationRoleV1::CodecValue => "value",
        ValueOperationRoleV1::CodecEncode => "encode",
        ValueOperationRoleV1::CodecDecode => "decode",
        ValueOperationRoleV1::CodecToJson => "toJson",
        ValueOperationRoleV1::CodecFromJson => "fromJson",
        ValueOperationRoleV1::CodecSchema => "schema",
        ValueOperationRoleV1::CodecIdentity => "version",
        _ => return owner.reject(rejected(E::ProjectionMismatch)),
    };
    tokens.syntax(";const selectedHelper=", owner)?;
    match entry.adapters {
        EmittedPorts::Direct { .. } => {
            tokens.identifier(family.binding, owner)?;
            tokens.syntax(".value.compiled(selectedCodec.value,", owner)?;
        }
        EmittedPorts::V2 { .. } => {
            tokens.push(
                crate::semantic::render::typescript::text::TypeScriptTokenV1::CodecCall {
                    namespace: input.imports.runtime_namespace,
                    entry: Some(entry_index),
                    export:
                        crate::semantic::target_resource::CodecRuntimeSignatureV1::CompiledEntry,
                },
                owner,
            )?;
            tokens.syntax("", owner)?;
            tokens.identifier(family.binding, owner)?;
            tokens.syntax(".value,selectedCodec.value,", owner)?;
        }
    }
    tokens.string(name, owner)?;
    tokens.syntax(
        ");if(selectedHelper.kind===\"err\")return selectedHelper",
        owner,
    )?;
    if matches!(entry.adapters, EmittedPorts::V2 { .. }) {
        tokens.syntax(";const boundary=", owner)?;
        tokens.push(
            crate::semantic::render::typescript::text::TypeScriptTokenV1::CodecCall {
                namespace: input.imports.runtime_namespace,
                entry: Some(entry_index),
                export: crate::semantic::target_resource::CodecRuntimeSignatureV1::SelectedBoundary,
            },
            owner,
        )?;
        tokens.syntax("binder,selection.owners.codecSupport[", owner)?;
        tokens.string(family.name, owner)?;
        tokens.syntax("],", owner)?;
        tokens.string(name, owner)?;
        tokens.syntax(",selectedHelper.value);if(boundary.kind===\"err\")return boundary;const helper=boundary.value", owner)
    } else {
        tokens.syntax(";const helper=selectedHelper.value", owner)
    }
}

pub(in crate::semantic::render::typescript::factory::factory_source) fn dynamic<'a, 'f: 'a>(
    tokens: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    ty: TypeId,
    role: crate::semantic::target_resource::CodecRuntimeRoleV1,
    entry_index: u32,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    use crate::semantic::target_resource::CodecRuntimeRoleV1 as R;
    let name = match role {
        R::Encode => "encode",
        R::Decode => "decode",
        R::ToJson => "toJson",
        R::FromJson => "fromJson",
        R::Schema => "schema",
        R::Version => "version",
        R::Value => return owner.reject(rejected(E::ProjectionMismatch)),
    };
    let family = native_types::find(ty, input.families.types, owner)?;
    tokens.syntax(";const boundary=", owner)?;
    tokens.push(
        TypeScriptTokenV1::CodecCall {
            namespace: input.imports.runtime_namespace,
            entry: Some(entry_index),
            export: crate::semantic::target_resource::CodecRuntimeSignatureV1::DynamicBoundary,
        },
        owner,
    )?;
    tokens.syntax("binder,selection.owners.codecSupport[", owner)?;
    tokens.string(family.name, owner)?;
    tokens.syntax("],", owner)?;
    tokens.string(name, owner)?;
    tokens.syntax(",", owner)?;
    tokens.identifier(family.binding, owner)?;
    tokens.syntax(".value.", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax(
        ");if(boundary.kind===\"err\")return boundary;const helper=boundary.value",
        owner,
    )
}

pub(in crate::semantic::render::typescript::factory::factory_source) fn scope<'a, 'f: 'a>(
    tokens: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    entry: &LeafFactoryEntry<'a, 'f>,
    index: u32,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if matches!(entry.port, LeafPort::Unit) {
        tokens.syntax("(scope)=>{\n", owner)?;
    } else if matches!(entry.adapters, EmittedPorts::V2 { .. }) {
        tokens.syntax("(scope)=>{const selected=", owner)?;
        tokens.push(
            TypeScriptTokenV1::CodecCall {
                namespace: input.imports.runtime_namespace,
                entry: Some(index),
                export: crate::semantic::target_resource::CodecRuntimeSignatureV1::ScopeLeaf,
            },
            owner,
        )?;
        tokens.syntax("scope,helper);if(selected.kind===\"err\")return selected;const invoke=selected.value;\n", owner)?;
    } else {
        tokens.syntax("(scope)=>{const selected=scope.use(helper);if(selected.kind===\"err\")return selected;const invoke=selected.value;\n", owner)?;
    }
    Ok(())
}
