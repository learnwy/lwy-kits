//! Shared old and Codec resource validation under one Work owner.
use super::*;
pub(in crate::semantic::target_resource) fn inner(
    owner: &mut ResolvedTargetTypeResourceV1,
    bundle: &super::super::super::super::graph::provenance::artifact_source::ArtifactSource<'_>,
    resource_bytes: u64,
    internal_hasher: Option<&InternalHasherSupportInputsV1<'_>>,
    codec: Option<&CodecRuntimeResourceV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let resource = owner.data.as_ref().ok_or(E::Encoding)?;
    k.work.resource_stage("validate_limits");
    let origins = {
        if resource.schema != "lwy.target-type-resource"
            || resource.major != 1
            || resource.minor != expected_minor(&resource.api, internal_hasher.is_some(), k)?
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
        if total > owner.limits.artifact_bytes {
            k.work
                .note_resource_bound("artifact_bytes", total, owner.limits.artifact_bytes);
            return Err(E::Limit);
        }
        let files = resource.artifacts.len().checked_add(1).ok_or(E::Limit)? as u64;
        let file_limit = u64::from(owner.limits.artifact_files);
        if files > file_limit {
            k.work
                .note_resource_bound("artifact_files", files, file_limit);
            return Err(E::Limit);
        }
        let definitions = resource.definitions.len() as u64;
        if definitions > owner.limits.type_nodes {
            k.work
                .note_resource_bound("type_nodes", definitions, owner.limits.type_nodes);
            return Err(E::Limit);
        }
        k.work.resource_stage("validate_provenance");
        if let Some(codec) = codec {
            super::super::super::super::graph::provenance::provenance::validate_codec(
                resource, codec, k,
            )?
        } else {
            super::super::super::super::graph::provenance::provenance::validate(resource, k)?
        }
    };
    k.work.poll().map_err(|_| E::Limit)?;
    k.work.resource_stage("validate_definitions");
    let admitted = super::super::super::super::kernel::internal_hasher::admit(
        &resource.request,
        &resource.declarations,
        &resource.binding,
        None,
        internal_hasher,
        None,
        k,
    )?;
    super::super::super::super::kernel::internal_hasher::bodies(
        &resource.definitions,
        &admitted,
        k,
    )?;
    super::super::super::super::graph::definitions::validate(
        resource,
        &mut owner.graph,
        &mut owner.references,
        k,
    )?;
    k.work.poll().map_err(|_| E::Limit)?;
    k.work.resource_stage("validate_declarations");
    super::super::super::super::graph::declarations::validate(resource, k)?;
    k.work.poll().map_err(|_| E::Limit)?;
    k.work.resource_stage("validate_artifacts");
    let symbols = super::super::super::super::graph::provenance::artifacts::validate(
        resource, bundle, &origins, k,
    )?;
    k.work.poll().map_err(|_| E::Limit)?;
    k.work.resource_stage("validate_helpers");
    if let Some(codec) = codec {
        super::super::super::super::validate_codec_source_associations(
            &codec.abi,
            &resource.request,
            &resource.helper_requirements,
            &resource.request.helper_contracts,
            k,
        )?;
        super::super::super::super::codec::helpers::validate_codec(resource, codec, bundle, k)?;
    } else {
        super::super::super::super::codec::helpers::validate(resource, k)?;
    }
    k.work.poll().map_err(|_| E::Limit)?;
    k.work.resource_stage("validate_codecs");
    super::super::super::super::codec::codecs::validate(resource, k)?;
    k.work.poll().map_err(|_| E::Limit)?;
    k.work.resource_stage("validate_range");
    owner.range =
        super::super::super::super::graph::ranges::companion(resource, bundle, &symbols, k)?;
    k.work.resource_stage("validate_joins");
    super::super::super::super::graph::joins::validate(
        resource,
        &owner.graph,
        &origins,
        &symbols,
        owner.range.as_ref(),
        k,
    )?;
    super::super::super::super::kernel::internal_hasher::api(resource, &admitted, k)?;
    if let Some(input) = internal_hasher {
        super::super::super::super::kernel::internal_hasher::imports(resource, input, k)?;
    }
    owner.binding_key = k.key(&resource.binding)?;
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(())
}
