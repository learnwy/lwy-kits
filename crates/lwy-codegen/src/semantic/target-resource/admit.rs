//! Single real reader/encoder pipeline, with integrity before strict parsing.
use super::{kernel::Kernel, wire_parse, wire_read::Reader, wire_write, *};
use crate::semantic::{render_control::*, request::*, symbol::*, target_types::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeMap;
pub(super) struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
pub(super) const PATH: &str = "lwy.target-type-resource.v1.json";
pub(super) const MEDIA: &str = "application/vnd.lwy.target-type-resource+json";
fn limits(limits: &RenderLimits) -> Result<(), E> {
    if limits.type_nodes == 0
        || limits.artifact_files == 0
        || limits.artifact_bytes == 0
        || limits.steps == 0
    {
        Err(E::Limit)
    } else {
        Ok(())
    }
}
pub(super) fn decode(
    bytes: &[u8],
    limits: RenderLimits,
    work: &mut RenderWorkV1<'_>,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    let document = wire_parse::parse(bytes, work)?;
    let mut reader = Reader::new(document, work)?;
    let resource = reader.decode::<TargetTypeResourceV1>()?;
    let cleanup = reader.take_cleanup();
    Ok(ResolvedTargetTypeResourceV1 {
        data: Some(resource),
        range: None,
        graph: BTreeMap::new(),
        references: super::key_index::KeyIndex::empty(),
        binding_key: Vec::new(),
        limits,
        cleanup,
    })
}
pub(super) fn validate(
    owner: &mut ResolvedTargetTypeResourceV1,
    bundle: &super::artifact_source::ArtifactSource<'_>,
    resource_bytes: u64,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    {
        let resource = owner.data.as_ref().ok_or(E::Encoding)?;
        if resource.schema != "lwy.target-type-resource"
            || resource.major != 1
            || resource.minor != if internal_hasher.is_some() { 1 } else { 0 }
        {
            return Err(E::Encoding);
        }
        limits(&resource.request.limits)?;
        owner.limits.type_nodes = owner
            .limits
            .type_nodes
            .min(resource.request.limits.type_nodes);
        owner.limits.artifact_files = owner
            .limits
            .artifact_files
            .min(resource.request.limits.artifact_files);
        owner.limits.artifact_bytes = owner
            .limits
            .artifact_bytes
            .min(resource.request.limits.artifact_bytes);
        owner.limits.steps = owner.limits.steps.min(resource.request.limits.steps);
        k.work
            .tighten_steps(owner.limits.steps)
            .map_err(|_| E::Limit)?;
        k.bytes = owner.limits.artifact_bytes;
        let mut total = resource_bytes;
        for artifact in &resource.artifacts {
            k.unit()?;
            total = total.checked_add(artifact.bytes).ok_or(E::Limit)?;
        }
        if total > owner.limits.artifact_bytes
            || resource.artifacts.len().checked_add(1).ok_or(E::Limit)?
                > owner.limits.artifact_files as usize
            || resource.definitions.len() as u64 > owner.limits.type_nodes
        {
            return Err(E::Limit);
        }
        super::provenance::validate(resource, k)?;
    }
    k.work.poll().map_err(|_| E::Limit)?;
    let resource = owner.data.as_ref().ok_or(E::Encoding)?;
    let admitted = super::internal_hasher::admit(
        &resource.request,
        &resource.declarations,
        &resource.binding,
        None,
        internal_hasher,
        None,
        k,
    )?;
    super::internal_hasher::bodies(&resource.definitions, &admitted, k)?;
    super::definitions::validate(owner, k)?;
    let resource = owner.data.as_ref().ok_or(E::Encoding)?;
    k.work.poll().map_err(|_| E::Limit)?;
    super::declarations::validate(resource, k)?;
    k.work.poll().map_err(|_| E::Limit)?;
    super::artifacts::validate(resource, bundle, k)?;
    k.work.poll().map_err(|_| E::Limit)?;
    super::helpers::validate(resource, k)?;
    k.work.poll().map_err(|_| E::Limit)?;
    super::codecs::validate(resource, k)?;
    k.work.poll().map_err(|_| E::Limit)?;
    owner.range = super::ranges::companion(resource, bundle, k)?;
    super::joins::validate(resource, owner.range.as_ref(), k)?;
    super::internal_hasher::api(resource, &admitted, k)?;
    if let Some(input) = internal_hasher {
        super::internal_hasher::imports(resource, input, k)?;
    }
    owner.binding_key = k.key(&resource.binding)?;
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(())
}
pub(super) fn read_with_work(
    bytes: &[u8],
    admission: &TargetResourceAdmissionV1,
    bundle: &dyn TargetArtifactBytesV1,
    work: &mut RenderWorkV1<'_>,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    read_with_internal_hasher_work(bytes, admission, bundle, None, None, work)
}
pub(super) fn read_with_internal_hasher_work(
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
            || resource.minor != if internal_hasher.is_some() { 1 } else { 0 }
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
        &super::artifact_source::ArtifactSource::External(bundle),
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
pub(super) struct ValidatedEncoding {
    artifact: ArtifactFile,
    owner: ResolvedTargetTypeResourceV1,
}
impl ValidatedEncoding {
    pub(super) fn into_parts(self) -> (ArtifactFile, ResolvedTargetTypeResourceV1) {
        (self.artifact, self.owner)
    }
}
pub(super) fn encode_with_work(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    work: &mut RenderWorkV1<'_>,
) -> Result<ArtifactFile, E> {
    let encoded = encode_validated_with_work(request, types, projection, work)?;
    Ok(encoded.artifact)
}
pub(super) fn encode_validated_with_work(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    work: &mut RenderWorkV1<'_>,
) -> Result<ValidatedEncoding, E> {
    encode_validated_with_internal_hasher_work(request, types, projection, None, work)
}
pub(super) fn encode_validated_with_internal_hasher_work(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    work: &mut RenderWorkV1<'_>,
) -> Result<ValidatedEncoding, E> {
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
    let bytes = wire_write::encode_record(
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
    let mut owner = decode(&bytes, request.limits.clone(), k.work)?;
    canonicalize(owner.data.as_mut().ok_or(E::Encoding)?, &mut k)?;
    let bytes = wire_write::encode(owner.data.as_ref().ok_or(E::Encoding)?, k.bytes, k.work)?;
    validate(
        &mut owner,
        &super::artifact_source::ArtifactSource::Owned(&types.rendered.files),
        bytes.len() as u64,
        internal_hasher,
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
fn canonicalize(resource: &mut TargetTypeResourceV1, k: &mut Kernel<'_, '_>) -> Result<(), E> {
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
    k.sort(&mut resource.binding.inputs, |input| input)?;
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
