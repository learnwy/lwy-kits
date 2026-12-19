//! Single real reader/encoder pipeline, with integrity before strict parsing.
use super::super::super::{
    kernel::Kernel, wire::codec::wire_parse, wire::codec::wire_read::Reader,
    wire::codec::wire_write, *,
};
use crate::semantic::{render_control::*, request::*, symbol::*, target_types::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeMap;
pub(in crate::semantic::target_resource) struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
pub(in crate::semantic::target_resource) const PATH: &str = "lwy.target-type-resource.v1.json";
pub(in crate::semantic::target_resource) const MEDIA: &str =
    "application/vnd.lwy.target-type-resource+json";
mod minor;
mod validate;
pub(in crate::semantic::target_resource) use minor::limits as validate_limits;
use minor::{expected_minor, limits};
pub(in crate::semantic::target_resource) fn decode(
    bytes: &[u8],
    limits: RenderLimits,
    work: &mut RenderWorkV1<'_>,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    decode_document(wire_parse::parse(bytes, work)?, limits, work)
}

fn decode_document(
    document: wire_parse::Document,
    limits: RenderLimits,
    work: &mut RenderWorkV1<'_>,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    let mut reader = Reader::new(document, work)?;
    let resource = reader.decode::<TargetTypeResourceV1>()?;
    let cleanup = reader.take_cleanup();
    Ok(ResolvedTargetTypeResourceV1 {
        data: Some(resource),
        range: None,
        graph: BTreeMap::new(),
        references: super::super::super::model::key_index::KeyIndex::empty(),
        binding_key: Vec::new(),
        limits,
        cleanup,
    })
}
pub(in crate::semantic::target_resource) fn validate(
    owner: &mut ResolvedTargetTypeResourceV1,
    bundle: &super::super::super::graph::provenance::artifact_source::ArtifactSource<'_>,
    resource_bytes: u64,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    validate::inner(owner, bundle, resource_bytes, internal_hasher, None, k)
}
pub(in crate::semantic::target_resource) fn validate_codec(
    owner: &mut ResolvedTargetTypeResourceV1,
    bundle: &super::super::super::graph::provenance::artifact_source::ArtifactSource<'_>,
    resource_bytes: u64,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    codec: &CodecRuntimeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    validate::inner(
        owner,
        bundle,
        resource_bytes,
        internal_hasher,
        Some(codec),
        k,
    )
}
pub(in crate::semantic::target_resource) fn read_with_work(
    bytes: &[u8],
    admission: &TargetResourceAdmissionV1,
    bundle: &dyn TargetArtifactBytesV1,
    work: &mut RenderWorkV1<'_>,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    read_with_internal_hasher_work(bytes, admission, bundle, None, None, work)
}
pub(in crate::semantic::target_resource) fn read_with_internal_hasher_work(
    bytes: &[u8],
    admission: &TargetResourceAdmissionV1,
    bundle: &dyn TargetArtifactBytesV1,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    expected_request: Option<&TypeEmissionRequest>,
    work: &mut RenderWorkV1<'_>,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    limits(&admission.limits)?;
    if admission.resource.path != PATH
        || admission.resource.kind != ArtifactKind::Resource
        || admission.resource.media_type != MEDIA
        || admission.resource.bytes != bytes.len() as u64
    {
        return Err(E::Integrity);
    }
    if bytes.len() as u64 > admission.limits.artifact_bytes {
        return Err(E::Limit);
    }
    let digest = render_digest_v1(bytes, work).map_err(|_| E::Limit)?;
    let mut k = Kernel {
        work,
        bytes: admission.limits.artifact_bytes,
    };
    if !k
        .work
        .compare_bytes(digest.0.as_bytes(), admission.resource.content.0.as_bytes())
        .map_err(|_| E::Limit)?
        .is_eq()
    {
        return Err(E::Integrity);
    }
    let mut owner = decode(bytes, admission.limits.clone(), k.work)?;
    {
        let resource = owner.data.as_ref().ok_or(E::Encoding)?;
        if resource.schema != "lwy.target-type-resource"
            || resource.major != 1
            || resource.minor != expected_minor(&resource.api, internal_hasher.is_some(), &mut k)?
        {
            return Err(E::Encoding);
        }
        if let Some(request) = expected_request {
            if !super::request_identity::equal(request, &resource.request, &mut k)? {
                return Err(E::RequestMismatch);
            }
        }
        if !k.equal(&resource.binding, &admission.expected_binding)? {
            return Err(E::RequestMismatch);
        }
        for origin in &admission.resource.origin_ids {
            if k.find(&resource.origins.entries, origin, |entry| &entry.id)?
                .is_none()
            {
                return Err(E::MissingReference);
            }
        }
    }
    validate(
        &mut owner,
        &super::super::super::graph::provenance::artifact_source::ArtifactSource::External(bundle),
        bytes.len() as u64,
        internal_hasher,
        &mut k,
    )?;
    Ok(owner)
}
/// Read a complete resource from its exact bytes, finite bundle and caller-trusted admission.
///
/// No filesystem, configuration, installed helper discovery or source authority is consulted.
pub fn read_target_type_resource_v1(
    bytes: &[u8],
    admission: &TargetResourceAdmissionV1,
    artifacts: &dyn TargetArtifactBytesV1,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    let probe = Continue;
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
        admission.limits.steps,
    )
    .map_err(|_| E::Limit)?;
    read_with_work(bytes, admission, artifacts, &mut work)
}
// Only this encoder constructs the pair, after canonical encoding and validation.
// Validation mutates reader indexes/caches, never the encoded data. Both values
// stay owned together until a caller consumes the handoff.
pub(in crate::semantic::target_resource) struct ValidatedEncoding {
    artifact: ArtifactFile,
    owner: ResolvedTargetTypeResourceV1,
}
impl ValidatedEncoding {
    pub(in crate::semantic::target_resource) fn into_parts(
        self,
    ) -> (ArtifactFile, ResolvedTargetTypeResourceV1) {
        (self.artifact, self.owner)
    }
}
pub(in crate::semantic::target_resource) fn encode_with_work(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    work: &mut RenderWorkV1<'_>,
) -> Result<ArtifactFile, E> {
    let encoded = encode_validated_with_work(request, types, projection, work)?;
    Ok(encoded.artifact)
}
pub(in crate::semantic::target_resource) fn encode_validated_with_work(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    work: &mut RenderWorkV1<'_>,
) -> Result<ValidatedEncoding, E> {
    encode_validated_with_internal_hasher_work(request, types, projection, None, work)
}
pub(in crate::semantic::target_resource) fn encode_validated_with_internal_hasher_work(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    work: &mut RenderWorkV1<'_>,
) -> Result<ValidatedEncoding, E> {
    work.resource_stage("resource_metadata");
    limits(&request.limits)?;
    let mut k = Kernel {
        work,
        bytes: request.limits.artifact_bytes,
    };
    let mut artifacts = Vec::new();
    artifacts
        .try_reserve_exact(types.rendered.files.len())
        .map_err(|_| E::Limit)?;
    for file in &types.rendered.files {
        k.unit()?;
        if file.path == PATH {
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
    let mut minor = 0u32;
    for definition in &projection.definitions {
        k.unit()?;
        if matches!(
            definition.body,
            DefinitionBodyV1::InternalHasherBorrow { .. }
        ) {
            minor = 1;
        }
    }
    if expected_minor(&types.api, minor == 1, &mut k)? == 2 {
        minor = 2;
    }
    k.work.resource_stage("decode_record");
    // The closed Writer supplies the draft syntax directly to the typed tape.
    // Keep the strict Reader and the same control boundary before decoding.
    let document = super::super::super::wire::wire_materialize::materialize_record(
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
        ],
        k.bytes,
        k.work,
    )?;
    k.poll()?;
    let mut owner = decode_document(document, request.limits.clone(), k.work)?;
    k.work.resource_stage("canonicalize_record");
    canonicalize(owner.data.as_mut().ok_or(E::Encoding)?, &mut k)?;
    k.work.resource_stage("encode_canonical");
    let bytes = wire_write::encode(owner.data.as_ref().ok_or(E::Encoding)?, k.bytes, k.work)?;
    k.work.resource_stage("validate_resource");
    validate(
        &mut owner,
        &super::super::super::graph::provenance::artifact_source::ArtifactSource::Owned(
            &types.rendered.files,
        ),
        bytes.len() as u64,
        internal_hasher,
        &mut k,
    )?;
    k.work.resource_stage("digest_resource");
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
    Ok(ValidatedEncoding {
        artifact: ArtifactFile {
            path: PATH.into(),
            kind: ArtifactKind::Resource,
            bytes,
            content,
            media_type: MEDIA.into(),
            origin_ids,
        },
        owner,
    })
}
pub(in crate::semantic::target_resource) fn canonicalize(
    resource: &mut TargetTypeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let nodes = &mut resource.request.graph.nodes;
    for index in 1..nodes.len() {
        let mut at = index;
        while at > 0 {
            k.unit()?;
            if nodes[at - 1].id < nodes[at].id {
                break;
            }
            if nodes[at - 1].id == nodes[at].id {
                return Err(E::DuplicateKey);
            }
            nodes.swap(at - 1, at);
            at -= 1;
        }
    }
    k.sort(&mut resource.request.module_names, |module| &module.module)?;
    k.sort(&mut resource.request.helper_contracts, |contract| {
        &contract.id
    })?;
    k.sort(&mut resource.declarations, |declaration| {
        &declaration.symbol
    })?;
    k.sort(&mut resource.layouts, |layout| &layout.symbol)?;
    k.sort(&mut resource.helper_imports, |import| &import.key)?;
    k.sort(&mut resource.helper_requirements, |requirement| {
        &requirement.contract_id
    })?;
    resource.binding.sort_input_rows(k)?;
    Ok(())
}
/// Encode real structural output with an explicit complete request-bound projection.
/// This cannot confer checked-source or private-factory authority.
pub fn target_type_resource_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
) -> Result<ArtifactFile, E> {
    let probe = Continue;
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
        request.limits.steps,
    )
    .map_err(|_| E::Limit)?;
    encode_with_work(request, types, projection, &mut work)
}
