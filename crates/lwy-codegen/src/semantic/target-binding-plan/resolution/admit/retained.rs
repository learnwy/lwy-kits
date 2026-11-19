//! Final reader over the exact admitted B and the plan moved into its file set.
use super::*;
use crate::semantic::target_resource::PreparedTargetTypesV1;

/// The admitted assembly's actual files paired with their original typed producer.
pub(super) struct RetainedArtifact<'a> {
    bytes: &'a [u8],
    plan: &'a RetainedBindingPlan<'a>,
    resource_bytes: &'a [u8],
    catalogue: Option<AdmittedProjectionSource<'a>>,
    files: Option<VerifiedAssemblyArtifacts<'a>>,
}
impl<'a> RetainedArtifact<'a> {
    pub(super) fn parts(
        self,
    ) -> (
        &'a [u8],
        &'a RetainedBindingPlan<'a>,
        &'a [u8],
        Option<AdmittedProjectionSource<'a>>,
        Option<VerifiedAssemblyArtifacts<'a>>,
    ) {
        (
            self.bytes,
            self.plan,
            self.resource_bytes,
            self.catalogue,
            self.files,
        )
    }
}

pub(in crate::semantic::target_binding_plan) fn read_retained_with_work(
    request: &TypeEmissionRequest,
    path: &str,
    assembly: &PreparedTargetTypesV1,
    plan: &RetainedBindingPlan<'_>,
    inputs: &TargetBindingInputsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBindingPlanV1, SourceTypeRenderErrorV1> {
    let view = assembly.read_with_work(owner)?;
    let context = Context::default();
    owner.with_wire(
        request,
        |k| {
            context.finalize(true, k, "binding_final_input", |k| {
                if !plan.matches(assembly)
                    || !std::ptr::eq(inputs.resource, view.resource)
                    || !std::ptr::eq(inputs.resource_artifact, view.resource_artifact)
                    || !std::ptr::addr_eq(inputs.artifacts, view.artifacts)
                {
                    return Err(R::RequestMismatch.into());
                }
                context.stage(k, "binding_final_request");
                request_matches(request, inputs, k)?;
                let catalogue = plan
                    .projection_source()
                    .and_then(|source| assembly.admitted_projection_source(request, source));
                context.stage(k, "binding_final_artifact");
                k.path(path)?;
                let bytes = view.artifacts.get(path).ok_or(R::Integrity)?;
                let path = super::super::super::symbols::copy_text(path, k)?;
                let artifact = k
                    .find(&view.resource.admitted_data().artifacts, &path, |a| &a.path)?
                    .ok_or(R::Integrity)?;
                // Assembly appended this canonical file after independently admitting
                // B. The resource, file, metadata and plan bytes share its immutable view.
                let canonical = view.types.rendered.files.last().ok_or(R::Integrity)?;
                let metadata = view.resource_artifact;
                if canonical.kind != metadata.kind
                    || !k.equal(&canonical.path, &metadata.path)?
                    || !k.equal(&canonical.content, &metadata.content)?
                    || !k.equal(&canonical.media_type, &metadata.media_type)?
                    || !k.equal(&canonical.origin_ids, &metadata.origin_ids)?
                {
                    return Err(R::Integrity.into());
                }
                let admission = TargetBindingAdmissionV1 {
                    artifact,
                    limits: &request.limits,
                    inputs,
                };
                Ok(SourceTargetBindingPlanV1 {
                    resolved: read(
                        PlanFile::Retained(RetainedArtifact {
                            bytes,
                            plan,
                            resource_bytes: &canonical.bytes,
                            catalogue,
                            files: assembly
                                .verified_owned_artifacts(inputs.resource, inputs.artifacts),
                        }),
                        &admission,
                        k,
                        &context,
                    )?,
                })
            })
        },
        |error| context.rejected(error),
    )
}
