//! Admission of the exact immutable projection used by successive candidates.
use super::super::{assembly::admission::work::RangeAttachment, *};
use super::{
    prepared_assembly::{AssemblyChecks, prepare_types},
    prepared_view::ProjectionMetadataOrigin,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, request::TypeEmissionRequest,
    target_types::TargetTypesV1, validate::RenderValidationContext,
};

/// Attempt-local proof of projection joins retained after a real candidate is admitted.
pub struct AdmittedTargetProjectionV1<'a> {
    inputs: &'a PreparedTargetTypeInputsV1<'a>,
    projection: &'a TargetResourceProjectionV1,
    range: RangeAttachment<'a>,
    metadata: Option<ProjectionMetadataOrigin>,
}
impl AdmittedTargetProjectionV1<'_> {
    pub(in crate::semantic::target_resource) fn check(
        &self,
        request: &TypeEmissionRequest,
        projection: &TargetResourceProjectionV1,
        options: &TargetTypeAssemblyOptionsV1<'_>,
        validation: &RenderValidationContext,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.inputs
            .check_inputs(request, options, validation, owner)?;
        if !std::ptr::eq(self.projection, projection) || !self.range.same(&owner.range_attachment())
        {
            return owner.reject(super::super::assembly::admission::source::mapped(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        Ok(())
    }

    pub(in crate::semantic::target_resource) fn view(&self) -> &PreparedTargetTypeViewV1 {
        self.inputs.view()
    }

    pub(in crate::semantic::target_resource) fn metadata_origin(
        &self,
    ) -> Option<&ProjectionMetadataOrigin> {
        self.metadata.as_ref()
    }

    /// Encode and admit distinct actual output after rechecking the original join's identity.
    pub fn assemble_with_work_v1(
        &self,
        types: &TargetTypesV1,
        projection: &TargetResourceProjectionV1,
        options: &TargetTypeAssemblyOptionsV1<'_>,
        validation: &RenderValidationContext,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
        prepare_types(
            owner.request(),
            super::super::assembly::assembly_candidate::AssemblyCandidate::Borrowed(types),
            projection,
            options,
            validation,
            AssemblyChecks::Admitted(self),
            owner,
        )
    }

    /// Admit the composed candidate and retain its owned files after all checks pass.
    pub fn assemble_owned_with_work_v1(
        &self,
        candidate: OwnedTargetTypesCandidateV1,
        projection: &TargetResourceProjectionV1,
        options: &TargetTypeAssemblyOptionsV1<'_>,
        validation: &RenderValidationContext,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
        let mut candidate = Some(candidate);
        prepare_types(
            owner.request(),
            super::super::assembly::assembly_candidate::AssemblyCandidate::Owned(&mut candidate),
            projection,
            options,
            validation,
            AssemblyChecks::Admitted(self),
            owner,
        )
    }
}

impl PreparedTargetTypeInputsV1<'_> {
    /// Admit the actual authoring output and retain this exact immutable projection.
    pub fn assemble_and_admit_prepared_projection_with_work_v1<'a, 'r: 'a>(
        &'a self,
        types: &TargetTypesV1,
        projection: &'a PreparedTargetProjectionV1,
        owner: &mut SourceTargetWorkV1<'r, '_>,
    ) -> Result<(PreparedTargetTypesV1, AdmittedTargetProjectionV1<'a>), SourceTypeRenderErrorV1>
    {
        self.check_work(owner)?;
        owner.unit()?;
        if !self
            .projection_metadata
            .as_ref()
            .is_some_and(|origin| origin.same(projection.metadata()))
        {
            return owner.reject(super::super::assembly::admission::source::mapped(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        let (assembly, mut admitted) =
            self.assemble_and_admit_projection_with_work_v1(types, projection.projection(), owner)?;
        admitted.metadata = Some(projection.metadata().clone());
        Ok((assembly, admitted))
    }

    /// Admit authoring output and retain its guarded projection joins for later output.
    pub fn assemble_and_admit_projection_with_work_v1<'a, 'r: 'a>(
        &'a self,
        types: &TargetTypesV1,
        projection: &'a TargetResourceProjectionV1,
        owner: &mut SourceTargetWorkV1<'r, '_>,
    ) -> Result<(PreparedTargetTypesV1, AdmittedTargetProjectionV1<'a>), SourceTypeRenderErrorV1>
    {
        let assembly = self.assemble_with_work_v1(types, projection, owner)?;
        let admitted = AdmittedTargetProjectionV1 {
            inputs: self,
            projection,
            range: owner.range_attachment(),
            metadata: None,
        };
        Ok((assembly, admitted))
    }
}
