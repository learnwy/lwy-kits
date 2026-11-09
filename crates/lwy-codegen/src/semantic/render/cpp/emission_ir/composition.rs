//! Composition from genuine Source and prepared canonical plan owners.
use super::*;
impl CppTargetEmissionV1<'_> {
    /// Add actual Source writer bytes/mappings before final resource assembly.
    /// The returned ordinary candidate confers no Source or finalization authority.
    pub fn compose_source_with_work_v1(
        &self,
        source: &ArtifactFile,
        mappings: &[GeneratedMapping],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(super::super::driver::wire_error(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        work.with_wire(
            self.request,
            |k| {
                super::super::composition::compose(
                    &self.types,
                    source,
                    mappings,
                    None,
                    self.request,
                    k,
                )
            },
            super::super::driver::wire_error,
        )
        .map(OwnedTargetTypesCandidateV1::into_types)
    }
    /// Include the exact canonical prepared plan required by the final reader.
    /// No caller-supplied serialization or plan/resource hash is substituted.
    pub fn compose_bound_source_with_work_v1(
        &self,
        source: &ArtifactFile,
        mappings: &[GeneratedMapping],
        binding: &crate::semantic::target_binding_plan::PreparedTargetBindingV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
        self.compose_owned_bound_source_with_work_v1(source, mappings, binding, work)
            .map(OwnedTargetTypesCandidateV1::into_types)
    }

    /// Compose the exact plan artifact into a one-use candidate for private assembly.
    pub fn compose_owned_bound_source_with_work_v1(
        &self,
        source: &ArtifactFile,
        mappings: &[GeneratedMapping],
        binding: &crate::semantic::target_binding_plan::PreparedTargetBindingV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<OwnedTargetTypesCandidateV1, SourceTypeRenderErrorV1> {
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(super::super::driver::wire_error(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        let plan = binding.plan_artifact_for_composition(work)?;
        work.with_wire(
            self.request,
            |k| {
                super::super::composition::compose(
                    &self.types,
                    source,
                    mappings,
                    Some(plan),
                    self.request,
                    k,
                )
            },
            super::super::driver::wire_error,
        )
    }
}
