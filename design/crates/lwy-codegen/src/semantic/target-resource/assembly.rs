//! Shared controlled completion for actual target-emitter output, never a target stub.
use super::{kernel::Kernel, *};
use crate::semantic::{render_control::*, request::*, symbol::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
use admission::admit;
use assembly_candidate::AssemblyCandidate;

pub(in crate::semantic::target_resource) mod admission;
pub(in crate::semantic::target_resource) mod assembly_candidate;
pub(in crate::semantic::target_resource) mod build;
pub(in crate::semantic::target_resource) mod legacy_assembly;
pub(in crate::semantic::target_resource) mod output_storage;
mod projection;
use projection::admit_projection;
/// Complete an actual target's in-memory output under the accepted shared source kernels.
///
/// Target renderers supply real declarations and bytes. This validates current public
/// metadata, encodes/admit-checks the complete resource, and publishes one private
/// output owner. It does not compile target code, create checked source authority or
/// replace the caller's live guard, behavior emission and publication checks.
pub fn assemble_source_target_types_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    range: Option<&SourceValidatedRangeRequestV1<'_>>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.control, range)?;
    assemble_source_target_types_with_work_v1(
        request, types, projection, options, validation, &mut owner,
    )
}
/// Complete actual target output without resetting planning, emission or Range work.
/// The fixed Range admission was already charged once when this owner was created.
pub fn assemble_source_target_types_with_work_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.control))?;
    let range = owner.range;
    let work = &mut owner.work;
    let result = {
        let mut k = Kernel {
            work: &mut *work,
            bytes: request.limits.artifact_bytes,
        };
        let assembly = TargetTypeAssemblyOptionsV1 {
            internal_hasher: options.internal_hasher,
            structural: options.structural,
            binding: options.binding,
            resource_inputs: options.resource_inputs,
        };
        prepare(
            request,
            types,
            projection,
            &assembly,
            validation,
            AssemblyRange {
                inputs: range.map(|range| range.structural.inputs()),
                source_binding: range.map(|range| range.binding()),
            },
            &mut k,
        )
        .and_then(legacy_assembly::publish)
    };
    match result {
        Ok(owner) => Ok(owner),
        Err(error) => work.reject(admission::source::mapped(error)),
    }
}
pub(super) struct AssemblyRange<'a> {
    pub(super) inputs: Option<RangeRenderInputsV1<'a>>,
    pub(super) source_binding: Option<&'a TargetRequestBindingV1>,
}
pub(super) fn prepare(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    attachment: AssemblyRange<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<RetainedAssembly, E> {
    prepare_with_codec(
        request,
        AssemblyCandidate::Borrowed(types),
        projection,
        options,
        ProjectionAdmission {
            validation,
            attachment,
        },
        None,
        k,
    )
}
pub(super) struct ProjectionAdmission<'a, 'r> {
    pub(super) validation: &'a RenderValidationContext,
    pub(super) attachment: AssemblyRange<'r>,
}
pub(super) fn prepare_with_codec(
    request: &TypeEmissionRequest,
    candidate: AssemblyCandidate<'_>,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    input: ProjectionAdmission<'_, '_>,
    codec: Option<(&CodecRuntimeResourceV1, &CodecRuntimeAbiV1)>,
    k: &mut Kernel<'_, '_>,
) -> Result<RetainedAssembly, E> {
    let ProjectionAdmission {
        validation,
        attachment,
    } = input;
    admit_projection(request, projection, options, validation, attachment, k)?;
    prepare_output(request, candidate, projection, options, codec, k)
}
/// Admit the distinct candidate and retain only its own validated output.
pub(super) fn prepare_output(
    request: &TypeEmissionRequest,
    candidate: AssemblyCandidate<'_>,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    codec: Option<(&CodecRuntimeResourceV1, &CodecRuntimeAbiV1)>,
    k: &mut Kernel<'_, '_>,
) -> Result<RetainedAssembly, E> {
    // Consume the owner validated against these same immutable artifact inputs.
    // Its canonical data produced the exact returned bytes; no fresh meter,
    // external callback or second decode/validation pass is needed.
    let types = candidate.types();
    let (artifact, resource, codec_runtime) = match codec {
        None => {
            let (artifact, resource) = admit::encode_validated_with_internal_hasher_work(
                request,
                types,
                projection,
                options.internal_hasher,
                k.work,
            )?
            .into_parts();
            (artifact, resource, None)
        }
        Some((codec, expected)) => {
            let encoded = super::codec::codec_runtime::encode_codec_structure(
                request,
                types,
                projection,
                codec,
                &options.structural.package,
                expected,
                options.internal_hasher,
                k.work,
            )?;
            let (mut resource, payload) = encoded.owner.into_parts()?;
            let copied = super::codec::codec_runtime::CodecPayload::copy(&payload, k);
            use super::wire::Wire;
            payload.discard(&mut resource.cleanup);
            (encoded.artifact, resource, Some(copied?))
        }
    };
    let (mut files, owned) = match candidate {
        AssemblyCandidate::Borrowed(types) => {
            k.work.resource_stage("copy_artifacts");
            (copy_files(&types.rendered.files, k)?, None)
        }
        AssemblyCandidate::Owned(candidate) => {
            k.work.resource_stage("retain_output");
            let mut candidate = candidate.take().expect("live assembly candidate");
            let mut files = candidate.take_files();
            if files.len() == files.capacity() {
                let needed = files.len().checked_add(1).ok_or(E::Limit)?;
                k.admit_items(needed as u64)?;
                for _ in &files {
                    k.unit()?;
                }
                files.try_reserve_exact(1).map_err(|_| E::Limit)?;
            }
            k.unit()?;
            (files, Some(candidate))
        }
    };
    files.push(artifact);
    k.poll()?;
    Ok(RetainedAssembly {
        files,
        resource,
        codec_runtime,
        owned,
    })
}

fn copy_files(input: &[ArtifactFile], k: &mut Kernel<'_, '_>) -> Result<Vec<ArtifactFile>, E> {
    let mut files = Vec::new();
    files
        .try_reserve_exact(input.len().checked_add(1).ok_or(E::Limit)?)
        .map_err(|_| E::Limit)?;
    for file in input {
        k.unit()?;
        let mut bytes =
            RenderBufferV1::new(file.bytes.len() as u64, k.bytes, k.work).map_err(|_| E::Limit)?;
        bytes
            .append(&file.bytes, k.bytes, k.work)
            .map_err(|_| E::Limit)?;
        let bytes = bytes.finish(k.work).map_err(|_| E::Limit)?;
        files.push(ArtifactFile {
            path: k.copy(&file.path)?,
            kind: file.kind,
            bytes,
            content: k.copy(&file.content)?,
            media_type: k.copy(&file.media_type)?,
            origin_ids: k.copy(&file.origin_ids)?,
        });
    }
    Ok(files)
}
pub(super) struct RetainedAssembly {
    pub(super) files: Vec<ArtifactFile>,
    pub(super) resource: ResolvedTargetTypeResourceV1,
    pub(super) codec_runtime: Option<super::codec::codec_runtime::CodecPayload>,
    pub(super) owned: Option<OwnedTargetTypesCandidateV1>,
}

#[cfg(test)]
mod tests;
