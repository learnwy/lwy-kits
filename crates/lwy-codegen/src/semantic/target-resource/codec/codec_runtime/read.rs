//! Private minor-3 reader. Structural admission alone is not emitted-code authority.
use super::*;
use crate::semantic::{
    render_control::{RenderWorkV1, render_digest_v1},
    request::{RenderLimits, TypeEmissionRequest},
    target_resource::{
        TargetResourceReadErrorV1 as E, graph::provenance::artifact_source::ArtifactSource,
        kernel::Kernel, wire::Wire, wire::codec::wire_parse, wire::codec::wire_read::Reader,
    },
    target_types::TargetPackagePlanV1,
};
use std::collections::BTreeMap;

/// Retains the decoded Codec payload alongside the exact base reader and its cleanup owner.
pub(in crate::semantic::target_resource) struct CodecResourceRead {
    pub(super) base: Option<ResolvedTargetTypeResourceV1>,
    pub(super) codec: Option<CodecRuntimeResourceV1>,
}
impl Drop for CodecResourceRead {
    fn drop(&mut self) {
        if let (Some(codec), Some(base)) = (self.codec.take(), self.base.as_mut()) {
            codec.discard(&mut base.cleanup);
        }
    }
}

/// Read and validate the original closed resource and independent ABI data.
/// Actual emitted imports/returned functions still need a separate same-Work join.
#[expect(
    clippy::too_many_arguments,
    reason = "The reader joins original request, descriptor, artifact and control owners"
)]
// Remove when protected read-back verifies external artifact bytes and expected ABI under original Work.
#[expect(
    dead_code,
    reason = "Retain independent artifact and ABI admission for minor-3 Codec resources."
)]
pub(super) fn read_structure(
    bytes: &[u8],
    admission: &TargetResourceAdmissionV1,
    artifacts: &dyn TargetArtifactBytesV1,
    package: &TargetPackagePlanV1,
    expected_abi: &CodecRuntimeAbiV1,
    expected_request: &TypeEmissionRequest,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    work: &mut RenderWorkV1<'_>,
) -> Result<CodecResourceRead, E> {
    super::super::super::assembly::admission::admit::validate_limits(&admission.limits)?;
    if admission.resource.path != super::super::super::assembly::admission::admit::PATH
        || admission.resource.kind != crate::semantic::symbol::ArtifactKind::Resource
        || admission.resource.media_type != super::super::super::assembly::admission::admit::MEDIA
        || admission.resource.bytes != bytes.len() as u64
        || bytes.len() as u64 > admission.limits.artifact_bytes
    {
        return Err(E::Integrity);
    }
    let digest = render_digest_v1(bytes, work).map_err(|_| E::Limit)?;
    let mut k = Kernel {
        work,
        bytes: admission.limits.artifact_bytes,
    };
    if !k
        .compare_bytes(digest.0.as_bytes(), admission.resource.content.0.as_bytes())?
        .is_eq()
    {
        return Err(E::Integrity);
    }
    let mut result = decode(bytes, admission.limits.clone(), k.work)?;
    let base = result
        .base
        .as_ref()
        .and_then(|base| base.data.as_ref())
        .ok_or(E::Encoding)?;
    let codec = result.codec.as_ref().ok_or(E::Encoding)?;
    if !k
        .compare_bytes(base.schema.as_bytes(), b"lwy.target-type-resource")?
        .is_eq()
        || !super::super::super::assembly::admission::request_identity::equal(
            expected_request,
            &base.request,
            &mut k,
        )?
        || !k.equal(&base.binding, &admission.expected_binding)?
        || !k.equal(&codec.abi, expected_abi)?
    {
        return Err(E::RequestMismatch);
    }
    for origin in &admission.resource.origin_ids {
        if k.find(&base.origins.entries, origin, |entry| &entry.id)?
            .is_none()
        {
            return Err(E::MissingReference);
        }
    }
    super::validate_codec_runtime_descriptor(&codec.abi, package, &mut k)?;
    super::super::super::assembly::admission::admit::validate_codec(
        result.base.as_mut().ok_or(E::Encoding)?,
        &ArtifactSource::External(artifacts),
        bytes.len() as u64,
        internal_hasher,
        codec,
        &mut k,
    )?;
    Ok(result)
}

/// Decode a minor-3 record into an owned base and an independently retained payload.
pub(super) fn decode(
    bytes: &[u8],
    limits: RenderLimits,
    work: &mut RenderWorkV1<'_>,
) -> Result<CodecResourceRead, E> {
    let document = wire_parse::parse(bytes, work)?;
    let mut reader = Reader::new(document, work)?;
    let decoded = reader.decode::<TargetTypeResourceV3>()?;
    let cleanup = reader.take_cleanup();
    let TargetTypeResourceV3 {
        schema,
        major,
        minor,
        binding,
        request,
        declarations,
        definitions,
        type_map,
        api,
        layouts,
        type_symbols,
        alias_symbols,
        operation_links,
        symbol_bindings,
        helper_imports,
        helper_requirements,
        codec_projections,
        range_bindings,
        range_companion,
        artifacts: refs,
        origins,
        codec_runtime,
    } = decoded;
    let shape = major == 1 && minor == 3;
    let base = TargetTypeResourceV1 {
        schema,
        major,
        minor: 2,
        binding,
        request,
        declarations,
        definitions,
        type_map,
        api,
        layouts,
        type_symbols,
        alias_symbols,
        operation_links,
        symbol_bindings,
        helper_imports,
        helper_requirements,
        codec_projections,
        range_bindings,
        range_companion,
        artifacts: refs,
        origins,
    };
    let result = CodecResourceRead {
        base: Some(ResolvedTargetTypeResourceV1 {
            data: Some(base),
            range: None,
            graph: BTreeMap::new(),
            references: super::super::super::model::key_index::KeyIndex::empty(),
            binding_key: Vec::new(),
            limits,
            cleanup,
        }),
        codec: Some(codec_runtime),
    };
    if !shape {
        return Err(E::Encoding);
    }
    Ok(result)
}

impl CodecResourceRead {
    pub(in crate::semantic::target_resource) fn into_parts(
        mut self,
    ) -> Result<(ResolvedTargetTypeResourceV1, CodecRuntimeResourceV1), E> {
        let codec = self.codec.take().ok_or(E::Encoding)?;
        let base = self.base.take().ok_or(E::Encoding)?;
        Ok((base, codec))
    }
}
