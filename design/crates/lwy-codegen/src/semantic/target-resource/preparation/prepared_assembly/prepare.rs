//! Fresh or retained structural admission of distinct emitted outputs.
use super::super::super::{
    assembly::RetainedAssembly, assembly::assembly_candidate::AssemblyCandidate,
};
use super::*;

pub(in crate::semantic::target_resource) enum AssemblyChecks<'a> {
    Fresh(Option<(&'a CodecRuntimeResourceV1, &'a CodecRuntimeAbiV1)>),
    Prepared(&'a PreparedTargetTypeViewV1),
    Admitted(&'a AdmittedTargetProjectionV1<'a>),
}

/// Assemble once under the original meter, retaining resource and artifact ownership.
/// This performs full final resource admission; it does not publish a bound result.
pub fn prepare_target_types_with_work_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
    prepare_types(
        request,
        AssemblyCandidate::Borrowed(types),
        projection,
        options,
        validation,
        AssemblyChecks::Fresh(None),
        owner,
    )
}
pub(in crate::semantic::target_resource) fn prepare_types(
    request: &TypeEmissionRequest,
    candidate: AssemblyCandidate<'_>,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    checks: AssemblyChecks<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    let (retained, codec) = match checks {
        AssemblyChecks::Fresh(codec) => (None, codec),
        AssemblyChecks::Prepared(view) => (Some(view), None),
        AssemblyChecks::Admitted(join) => {
            join.check(request, projection, options, validation, owner)?;
            (Some(join.view()), None)
        }
    };
    // Check every supplied definition before its metadata participates in assembly.
    // Plan expected projections from the original checked request, before inspecting
    // candidate output, and retain them separately through final admission.
    let expected_codecs = {
        let fresh;
        let view = match retained {
            Some(view) => view,
            None => {
                fresh = super::prepare_target_type_view_with_work_v1(
                    request, options, validation, owner,
                )?;
                &fresh
            }
        };
        if request.codecs.is_empty() {
            Vec::new()
        } else {
            let range = owner.range_inputs()?;
            let bindings = range.as_ref().map_or(&[][..], |inputs| inputs.bindings);
            view.with_checked_metadata(
                owner,
                |original, _, _, k| {
                    k.admit_items(original.codecs.len() as u64)
                        .map_err(|_| E::Limit)?;
                    let mut plans = Vec::new();
                    plans
                        .try_reserve_exact(original.codecs.len())
                        .map_err(|_| E::Limit)?;
                    for index in 0..original.codecs.len() {
                        k.unit()?;
                        plans.push(super::super::super::plan_codec_projection_with_kernel_v1(
                            original, bindings, index, k,
                        )?);
                    }
                    Ok::<_, E>(plans)
                },
                |error| {
                    super::super::super::assembly::admission::source::mapped_at(
                        error,
                        "assembly.codec-projection",
                    )
                },
            )?
        }
    };
    let identity = owner.bind_identity()?;
    let range = owner.range_inputs()?;
    let source_binding = owner.range.map(|range| range.binding());
    owner.with_wire(
        request,
        |k| {
            super::super::super::assembly::admission::work::with_resource_limits(k, |k| {
                let assembly = if matches!(checks, AssemblyChecks::Admitted(_)) {
                    super::super::super::assembly::prepare_output(
                        request, candidate, projection, options, codec, k,
                    )
                } else {
                    super::super::super::assembly::prepare_with_codec(
                        request,
                        candidate,
                        projection,
                        options,
                        super::super::super::assembly::ProjectionAdmission {
                            validation,
                            attachment: super::super::super::assembly::AssemblyRange {
                                inputs: range,
                                source_binding,
                            },
                        },
                        codec,
                        k,
                    )
                }?;
                let RetainedAssembly {
                    files,
                    resource,
                    codec_runtime,
                    owned,
                } = assembly;
                k.work.resource_stage("retain_output");
                // This join checked the same live immutable projection. The encoder
                // copies its dense definitions and type map verbatim and sorts
                // declarations by the same unique key used by the prepared closure.
                // The same checked request supplies the original origins unchanged;
                // resource admission checks their exact entries in the rendered table.
                // Binding inputs are also sorted, so check that canonical value
                // against the captured original before retaining the full proof.
                let projection_metadata = match checks {
                    AssemblyChecks::Admitted(join) if owned.is_some() => {
                        match join.metadata_origin() {
                            Some(origin)
                                if k.equal(
                                    &projection.binding,
                                    &resource.admitted_data().binding,
                                )? =>
                            {
                                Some(origin.clone())
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let file = files.last().ok_or(E::Integrity)?;
                let cleanup = if owned.is_none() {
                    let capacity = file.bytes.len().checked_mul(2).ok_or(E::Limit)?;
                    k.admit_items(capacity as u64)?;
                    Some(Cleanup::new(capacity)?)
                } else {
                    None
                };
                let resource_artifact = ArtifactRefV1 {
                    path: k.copy(&file.path)?,
                    kind: file.kind,
                    media_type: k.copy(&file.media_type)?,
                    bytes: file.bytes.len() as u64,
                    content: k.copy(&file.content)?,
                    origin_ids: k.copy(&file.origin_ids)?,
                };
                let data = resource.admitted_data();
                let rendered = RenderedTypes {
                    files,
                    symbols: k.copy(&data.type_symbols)?,
                    alias_symbols: k.copy(&data.alias_symbols)?,
                    helper_requirements: k.copy(&data.helper_requirements)?,
                    origins: k.copy(&data.origins)?,
                };
                let (artifacts, binding_plan) = if let Some(candidate) = owned {
                    // Resource canonicalization leaves the already decoded API intact.
                    let (api, cleanup, binding_plan) = candidate.into_api();
                    (
                        TypeOutputStorage::shared(TargetTypesV1 { rendered, api }, cleanup, k)?,
                        binding_plan,
                    )
                } else {
                    let cleanup = cleanup.ok_or(E::Integrity)?;
                    let api = k.copy(&data.api)?;
                    (
                        TypeOutputStorage::local(TargetTypesV1 { rendered, api }, cleanup),
                        None,
                    )
                };
                Ok(PreparedTargetTypesV1 {
                    artifacts,
                    resource,
                    codec_runtime,
                    expected_codecs,
                    resource_artifact,
                    identity,
                    binding_plan,
                    projection_metadata,
                })
            })
        },
        std::convert::identity,
    )
}
