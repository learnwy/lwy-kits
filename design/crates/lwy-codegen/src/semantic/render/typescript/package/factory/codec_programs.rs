//! Top-level compiled Codec code; retained functions never capture a run binder or lease.
use super::super::super::support_images::CodecSupport;
use super::super::super::{
    codec_source, native_types::*, representation::*, text::*, tokens::Tokens,
};
use crate::semantic::render::typescript::package::assembly::{collect, imports, json::Json};
use crate::semantic::render::typescript::package::core::model::*;
mod spans;
mod input;
use crate::semantic::{
    graph::{OriginId, Revision},
    render_control::SourceTypeRenderErrorV1,
    symbol::*,
    target_binding_plan::{
        GeneratedBodyPreInputsV1, GeneratedBodyPreInputsV2, PreparedTargetBindingV1,
    },
    target_resource::{CodecProjectionV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::TargetRenderOptionsV1,
};
pub(in crate::semantic::render::typescript::package) use input::CodecBody;
use input::{Names, named, profile};
use spans::marker;
#[expect(
    clippy::too_many_arguments,
    reason = "Codec emission joins independent source, profile, artifact and work owners"
)]
pub(in crate::semantic::render::typescript::package) fn emit(
    prepared: &PreparedTargetBindingV1<'_>,
    selected: &[CodecSupport],
    projections: &[CodecProjectionV1],
    input: &super::super::super::family_source::FamilyInput<'_>,
    options: &TargetRenderOptionsV1,
    contract: &Revision,
    body: CodecBody<'_, '_>,
    origin: OriginId,
    selected_origins: &[OriginId],
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if selected.is_empty() {
        return Ok(());
    }
    let family_key = body.family_key(prepared, owner)?;
    let request = owner.request();
    let mut all = reserve(selected.len(), owner)?;
    for selection in selected {
        owner.unit()?;
        let make =
            |prefix, k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>| {
                super::super::super::names::indexed(prefix, selection.request_index, k)
            };
        all.push(owner.with_wire(
            request,
            |k| {
                Ok(Names {
                    request_index: u32::try_from(selection.request_index).map_err(|_| E::Limit)?,
                    program: make("lwyCodecProgram", k)?,
                    run: make("lwyCodecRun", k)?,
                    value: make("lwyCodecValue", k)?,
                    encode: make("lwyCodecEncode", k)?,
                    decode: make("lwyCodecDecode", k)?,
                    to_json: make("lwyCodecToJson", k)?,
                    from_json: make("lwyCodecFromJson", k)?,
                    schema: make("lwyCodecSchema", k)?,
                    version: make("lwyCodecVersion", k)?,
                })
            },
            rejected,
        )?);
    }
    let runtime = imports::package(options, "@learnwy/app-core/runtime", owner)?;
    let values = imports::package(options, "@learnwy/app-core/values", owner)?;
    let standard = imports::package(options, "@learnwy/app-core/std", owner)?;
    let mut tokens = Tokens::new();
    for (namespace, package) in [
        (input.namespaces.runtime, &runtime),
        (input.namespaces.values, &values),
        (input.namespaces.standard, &standard),
    ] {
        tokens.syntax("import * as ", owner)?;
        tokens.identifier(namespace, owner)?;
        tokens.syntax(" from ", owner)?;
        tokens.string(&package.public_entry, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    for (ordinal, (selection, names)) in selected.iter().zip(&all).enumerate() {
        owner.unit()?;
        let index = u32::try_from(selection.request_index)
            .map_err(|_| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
        let projection = owner.with_wire(
            request,
            |k| {
                k.find(projections, &index, |entry| &entry.request_index)?
                    .ok_or(E::MissingReference)
            },
            rejected,
        )?;
        let payload = find(projection.root, input.types, owner)?;
        let source_origins = body.origins(projection, owner)?;
        if !matches!(
            payload.source.storage,
            StorageIr::Scalar(ScalarStorage::Boolean)
        ) || projection.identity.profile != crate::semantic::graph::CodecProfile::PortableJsonV1
        {
            return owner.reject(mismatch());
        }
        let mut codec_type = None;
        for ty in input.types {
            owner.unit()?;
            if matches!(&ty.source.storage, StorageIr::Codec { value, profile } if *value == projection.root && *profile == projection.identity.profile)
            {
                if codec_type.is_some() {
                    return owner.reject(rejected(E::DuplicateKey));
                }
                codec_type = Some(ty);
            }
        }
        let Some(codec_type) = codec_type else {
            return owner.reject(rejected(E::MissingReference));
        };
        let base = u32::try_from(
            ordinal
                .checked_mul(8)
                .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?,
        )
        .map_err(|_| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
        marker(&mut tokens, base, source_origins[0], true, owner)?;
        tokens.syntax("export function ", owner)?;
        named(&mut tokens, &names.run, owner)?;
        tokens.syntax("(binder:", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "GeneratedModuleBinderV1",
            owner,
        )?;
        tokens.syntax(",metadata:", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CodecRunMetadataV1",
            owner,
        )?;
        tokens.syntax(",inputs:", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CodecRunInputsV1",
            owner,
        )?;
        tokens.syntax("<boolean", owner)?;
        profile(&mut tokens, codec_type, owner)?;
        tokens.syntax(">):", owner)?;
        qualified(&mut tokens, input.namespaces.values, "Result", owner)?;
        tokens.syntax("<", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CodecBindingsV1",
            owner,
        )?;
        tokens.syntax("<boolean>,", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "GeneratedBindErrorV1",
            owner,
        )?;
        if body.is_v2() {
            tokens.syntax(">{const selected=", owner)?;
            codec_source::boolean_primitive_v2(&mut tokens, &input.namespaces, owner)?;
        } else {
            tokens.syntax(">{const p=binder.codecPrimitives(inputs.json);if(p.kind===\"err\")return p;const primitives=p.value;const selected=",owner)?;
            codec_source::primitive_for_run(&mut tokens, "primitives", payload, owner)?;
        }
        tokens.syntax(";if(selected.kind===\"err\")return selected;const primitive=selected.value;const definition:",owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "GeneratedCodecDefinitionV1",
            owner,
        )?;
        tokens.syntax("<boolean>={identity:metadata.identity,descriptor:metadata.descriptor,declaration:metadata.declaration,expectedDeclaration:metadata.declaration,maximumNodes:metadata.maximumNodes,value:inputs.value,bytes:inputs.bytes,json:inputs.json,helpers:[primitive.encode,primitive.decode,primitive.toJson,primitive.fromJson],helperNames:metadata.helperNames,requiredHelpers:metadata.requiredHelpers};",owner)?;
        if body.is_v2() {
            codec_source::primitive_worker_v2(
                &mut tokens,
                "result",
                "definition",
                "primitive",
                &input.namespaces,
                owner,
            )?;
        } else {
            codec_source::primitive_worker(
                &mut tokens,
                "result",
                "definition",
                "primitive",
                &input.namespaces,
                owner,
            )?;
        }
        tokens.syntax("return result;}\n", owner)?;
        marker(&mut tokens, base, source_origins[0], false, owner)?;
        marker(&mut tokens, base + 1, source_origins[0], true, owner)?;
        tokens.syntax("export function ", owner)?;
        named(&mut tokens, &names.value, owner)?;
        tokens.syntax("(family:", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CodecValueFamilyV1",
            owner,
        )?;
        tokens.syntax("<boolean", owner)?;
        profile(&mut tokens, codec_type, owner)?;
        tokens.syntax(">,source:", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CodecSelectionSourceV1",
            owner,
        )?;
        tokens.syntax("<boolean", owner)?;
        profile(&mut tokens, codec_type, owner)?;
        tokens.syntax(">){return family.materialize(source);}\n", owner)?;
        marker(&mut tokens, base + 1, source_origins[0], false, owner)?;
        for (offset, (name, method)) in [
            (&names.encode, "encode"),
            (&names.decode, "decode"),
            (&names.to_json, "toJson"),
            (&names.from_json, "fromJson"),
            (&names.schema, "schema"),
            (&names.version, "version"),
        ]
        .into_iter()
        .enumerate()
        {
            owner.unit()?;
            let label = base + 2 + offset as u32;
            marker(&mut tokens, label, source_origins[offset + 1], true, owner)?;
            tokens.syntax("export function ", owner)?;
            named(&mut tokens, name, owner)?;
            tokens.syntax("(bindings:", owner)?;
            qualified(
                &mut tokens,
                input.namespaces.runtime,
                "CodecBindingsV1",
                owner,
            )?;
            tokens.syntax("<boolean>){return bindings.", owner)?;
            tokens.identifier(method, owner)?;
            tokens.syntax(";}\n", owner)?;
            marker(&mut tokens, label, source_origins[offset + 1], false, owner)?;
        }
        tokens.syntax("export function ", owner)?;
        named(&mut tokens, &names.program, owner)?;
        tokens.syntax("(profile:", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CodecProgramProfileV1",
            owner,
        )?;
        tokens.syntax("):", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CompiledCodecProgramV1",
            owner,
        )?;
        tokens.syntax("<boolean", owner)?;
        profile(&mut tokens, codec_type, owner)?;
        tokens.syntax(">{return {candidate:{factoryContract:{component:", owner)?;
        tokens.string(&contract.component, owner)?;
        tokens.syntax(",major:", owner)?;
        tokens.push(
            TypeScriptTokenV1::Unsigned(u64::from(contract.major)),
            owner,
        )?;
        tokens.syntax(",minor:", owner)?;
        tokens.push(
            TypeScriptTokenV1::Unsigned(u64::from(contract.minor)),
            owner,
        )?;
        tokens.syntax(",patch:", owner)?;
        tokens.push(
            TypeScriptTokenV1::Unsigned(u64::from(contract.patch)),
            owner,
        )?;
        tokens.syntax(",content:", owner)?;
        tokens.string(&contract.content.0, owner)?;
        tokens.syntax("},stores:profile.stores,metadata:{identity:", owner)?;
        codec_source::identity(&mut tokens, &projection.identity, owner)?;
        tokens.syntax(",descriptor:", owner)?;
        codec_source::descriptor(
            &mut tokens,
            &projection.descriptor,
            &input.namespaces,
            owner,
        )?;
        tokens.syntax(",declaration:profile.declaration,maximumNodes:", owner)?;
        tokens.push(
            TypeScriptTokenV1::Unsigned(projection.descriptor.definitions.len() as u64),
            owner,
        )?;
        tokens.syntax(",helperNames:profile.helperNames,requiredHelpers:profile.requiredHelpers},payloadGraph:",owner)?;
        tokens.push(
            TypeScriptTokenV1::Unsigned(u64::from(projection.root.0)),
            owner,
        )?;
        tokens.syntax(",codecGraph:", owner)?;
        tokens.push(
            TypeScriptTokenV1::Unsigned(u64::from(codec_type.source.id.0)),
            owner,
        )?;
        tokens.syntax(",requestIndex:", owner)?;
        tokens.push(TypeScriptTokenV1::Unsigned(u64::from(index)), owner)?;
        tokens.syntax(",projection:", owner)?;
        let projection_key = owner.with_wire(request, |k| k.key(projection), rejected)?;
        spans::bytes(&mut tokens, &projection_key, owner)?;
        tokens.syntax(",family:", owner)?;
        spans::bytes(&mut tokens, &family_key, owner)?;
        tokens.syntax(",associations:[", owner)?;
        let association_keys = body.keys(prepared, selection.request_index, owner)?;
        for (position, key) in association_keys.iter().enumerate() {
            owner.unit()?;
            if position != 0 {
                tokens.syntax(",", owner)?;
            }
            spans::bytes(&mut tokens, key, owner)?;
        }
        tokens.syntax("]},buildRun:", owner)?;
        named(&mut tokens, &names.run, owner)?;
        tokens.syntax(",entries:{value:", owner)?;
        named(&mut tokens, &names.value, owner)?;
        for (key, name) in [
            ("encode", &names.encode),
            ("decode", &names.decode),
            ("toJson", &names.to_json),
            ("fromJson", &names.from_json),
            ("schema", &names.schema),
            ("version", &names.version),
        ] {
            owner.unit()?;
            tokens.syntax(",", owner)?;
            tokens.identifier(key, owner)?;
            tokens.syntax(":", owner)?;
            named(&mut tokens, name, owner)?;
        }
        tokens.syntax("}};}\n", owner)?;
    }
    let tokens = tokens.finish();
    let text = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin,
        }],
        owner,
    )?;
    drop(tokens);
    draft.codec_functions = spans::collect(all, &text.marked_spans, owner)?;
    let digest = owner.digest(&text.bytes)?;
    let mut origins = reserve(selected_origins.len(), owner)?;
    for selected in selected_origins {
        owner.unit()?;
        origins.push(*selected);
    }
    collect::artifact(
        draft,
        ArtifactFile {
            path: Json::text("lwy-codecs.ts", owner)?,
            bytes: text.bytes,
            content: digest,
            kind: ArtifactKind::TargetSource,
            media_type: Json::text("text/typescript", owner)?,
            origin_ids: origins,
        },
        origin,
        owner,
    )
}
