//! Canonical minor-3 source metadata; emitted-code authority remains a separate join.
use super::*;
use crate::semantic::{
    render_control::{RenderWorkV1, render_digest_v1},
    request::TypeEmissionRequest,
    symbol::{ArtifactFile, ArtifactKind},
    target_resource::{
        graph::provenance::artifact_source::ArtifactSource, kernel::Kernel,
        wire::codec::wire_write,
        TargetResourceReadErrorV1 as E,
    },
    target_types::{TargetPackagePlanV1, TargetTypesV1, ValueOperationRoleV1},
};

/// Candidate bytes and their single decoded owner, retained together.
pub(in crate::semantic::target_resource) struct CodecResourceEncoding {
    pub(in crate::semantic::target_resource) artifact: ArtifactFile,
    pub(in crate::semantic::target_resource) owner: super::read::CodecResourceRead,
}

#[expect(
    clippy::too_many_arguments,
    reason = "The encoder joins independently selected source, ABI, target and control owners"
)]
pub(in crate::semantic::target_resource) fn encode_structure(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    codec: &CodecRuntimeResourceV1,
    package: &TargetPackagePlanV1,
    expected_abi: &CodecRuntimeAbiV1,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    work: &mut RenderWorkV1<'_>,
) -> Result<CodecResourceEncoding, E> {
    super::super::super::assembly::admission::admit::validate_limits(&request.limits)?;
    let mut k = Kernel {
        work,
        bytes: request.limits.artifact_bytes,
    };
    super::validate_codec_runtime_descriptor(&codec.abi, package, &mut k)?;
    if !k.equal(&codec.abi, expected_abi)? {
        return Err(E::RequestMismatch);
    }
    let mut has_codec = false;
    for operation in &types.api.operations {
        k.unit()?;
        has_codec |= operation.role == ValueOperationRoleV1::CodecValue;
    }
    if !has_codec {
        return Err(E::ProjectionMismatch);
    }
    let mut artifacts = Vec::new();
    artifacts
        .try_reserve_exact(types.rendered.files.len())
        .map_err(|_| E::Limit)?;
    for file in &types.rendered.files {
        k.unit()?;
        if file.path == super::super::super::assembly::admission::admit::PATH {
            return Err(E::Integrity);
        }
        artifacts.push(ArtifactRefV1 {
            path: k.copy(&file.path)?,
            kind: file.kind,
            media_type: k.copy(&file.media_type)?,
            bytes: file.bytes.len() as u64,
            content: k.copy(&file.content)?,
            origin_ids: k.copy(&file.origin_ids)?,
        });
    }
    k.sort(&mut artifacts, |artifact| &artifact.path)?;
    let schema = String::from("lwy.target-type-resource");
    let major = 1u32;
    let minor = 3u32;
    let first = wire_write::encode_record(
        &[
            ("schema", &schema),
            ("major", &major),
            ("minor", &minor),
            ("binding", &projection.binding),
            ("request", request),
            ("declarations", &projection.declarations),
            ("definitions", &projection.definitions),
            ("type_map", &projection.type_map),
            ("api", &types.api),
            ("layouts", &projection.layouts),
            ("type_symbols", &types.rendered.symbols),
            ("alias_symbols", &types.rendered.alias_symbols),
            ("operation_links", &projection.operation_links),
            ("symbol_bindings", &projection.symbol_bindings),
            ("helper_imports", &projection.helper_imports),
            ("helper_requirements", &types.rendered.helper_requirements),
            ("codec_projections", &projection.codec_projections),
            ("range_bindings", &projection.range_bindings),
            ("range_companion", &projection.range_companion),
            ("artifacts", &artifacts),
            ("origins", &types.rendered.origins),
            ("codec_runtime", codec),
        ],
        k.bytes,
        k.work,
    )?;
    let mut owner = super::read::decode(&first, request.limits.clone(), k.work)?;
    super::super::super::assembly::admission::admit::canonicalize(
        owner
            .base
            .as_mut()
            .and_then(|base| base.data.as_mut())
            .ok_or(E::Encoding)?,
        &mut k,
    )?;
    let base = owner
        .base
        .as_ref()
        .and_then(|base| base.data.as_ref())
        .ok_or(E::Encoding)?;
    let payload = owner.codec.as_ref().ok_or(E::Encoding)?;
    let bytes = wire_write::encode_record(
        &[
            ("schema", &base.schema),
            ("major", &base.major),
            ("minor", &minor),
            ("binding", &base.binding),
            ("request", &base.request),
            ("declarations", &base.declarations),
            ("definitions", &base.definitions),
            ("type_map", &base.type_map),
            ("api", &base.api),
            ("layouts", &base.layouts),
            ("type_symbols", &base.type_symbols),
            ("alias_symbols", &base.alias_symbols),
            ("operation_links", &base.operation_links),
            ("symbol_bindings", &base.symbol_bindings),
            ("helper_imports", &base.helper_imports),
            ("helper_requirements", &base.helper_requirements),
            ("codec_projections", &base.codec_projections),
            ("range_bindings", &base.range_bindings),
            ("range_companion", &base.range_companion),
            ("artifacts", &base.artifacts),
            ("origins", &base.origins),
            ("codec_runtime", payload),
        ],
        k.bytes,
        k.work,
    )?;
    super::super::super::assembly::admission::admit::validate_codec(
        owner.base.as_mut().ok_or(E::Encoding)?,
        &ArtifactSource::Owned(&types.rendered.files),
        bytes.len() as u64,
        internal_hasher,
        payload,
        &mut k,
    )?;
    let content = render_digest_v1(&bytes, k.work).map_err(|_| E::Limit)?;
    let mut origin_ids = Vec::new();
    origin_ids
        .try_reserve_exact(types.rendered.origins.entries.len())
        .map_err(|_| E::Limit)?;
    for origin in &types.rendered.origins.entries {
        k.unit()?;
        origin_ids.push(origin.id);
    }
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(CodecResourceEncoding {
        artifact: ArtifactFile {
            path: super::super::super::assembly::admission::admit::PATH.into(),
            kind: ArtifactKind::Resource,
            media_type: super::super::super::assembly::admission::admit::MEDIA.into(),
            bytes,
            content,
            origin_ids,
        },
        owner,
    })
}
