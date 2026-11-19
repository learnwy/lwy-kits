//! V2 publication retains complete admitted body associations alongside ordinary target output.
use super::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{PreparedTargetTypesV1, SourceTargetWorkV1},
};
/// Complete target output with independently admitted V2 body metadata.
/// This does not grant a Source issuer or loaded-code authority.
pub struct TargetBoundTypesV2 {
    output: TargetBoundTypesV1,
    proof: GeneratedBodyProofV2,
}
impl TargetBoundTypesV2 {
    /// Complete ordinary types, API and emitted artifacts.
    pub fn types(&self) -> &crate::semantic::target_types::TargetTypesV1 {
        self.output.types()
    }
    /// Original request and selected input binding.
    pub fn binding(&self) -> &crate::semantic::target_resource::TargetRequestBindingV1 {
        self.output.binding()
    }
    /// Admitted neutral binding plan.
    pub fn plan(&self) -> &TargetBindingPlanV1 {
        self.output.plan()
    }
    /// Complete separately retained direct and Codec associations.
    pub fn body_proof(&self) -> &GeneratedBodyProofV2 {
        &self.proof
    }
}
/// Source-controlled V2 target output, retaining the original terminal guard.
pub struct SourceTargetBoundTypesV2 {
    output: TargetBoundTypesV2,
}
impl SourceTargetBoundTypesV2 {
    /// Check the original control before exposing the admitted target metadata.
    pub fn read<'s>(
        &'s self,
        control: &crate::semantic::render_control::SourceRenderControlV1<'_>,
    ) -> Result<&'s TargetBoundTypesV2, SourceTypeRenderErrorV1> {
        self.output.output.plan.read(control)?;
        Ok(&self.output)
    }
}
impl TargetBoundTypesV2 {
    pub(crate) fn into_source(self) -> SourceTargetBoundTypesV2 {
        SourceTargetBoundTypesV2 { output: self }
    }
}
/// V2 admission remains provisional until the original Work publication check.
pub struct FinalizedTargetBoundTypesV2 {
    output: FinalizedTargetBoundTypesV1,
    proof: GeneratedBodyProofV2,
}
impl FinalizedTargetBoundTypesV2 {
    /// Recheck the original attempt and actual assembly before borrowing ordinary output.
    pub fn read_with_work<'s>(
        &'s self,
        assembly: &PreparedTargetTypesV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s TargetBoundTypesV1, SourceTypeRenderErrorV1> {
        self.output.read_with_work(assembly, owner)
    }
    /// Borrow the admitted body records under the same original attempt.
    pub fn body_proof_with_work<'s>(
        &'s self,
        assembly: &PreparedTargetTypesV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s GeneratedBodyProofV2, SourceTypeRenderErrorV1> {
        self.output.read_with_work(assembly, owner)?;
        Ok(&self.proof)
    }
}
/// Admit original V2 definitions, actual typed emission and candidate links against real minor-3 output.
pub fn finalize_generated_target_bound_types_with_work_v2(
    prepared: &PreparedTargetBindingV1<'_>,
    assembly: &PreparedTargetTypesV1,
    declarations: &[BindingArtifactInputV1<'_>],
    body: &GeneratedBodyAdmissionV2<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<FinalizedTargetBoundTypesV2, SourceTypeRenderErrorV1> {
    let proof = prepared.admit_generated_body_v2_with_work(assembly, declarations, body, owner)?;
    let output = finalize_target_bound_types_with_work_v1(prepared, assembly, declarations, owner)?;
    Ok(FinalizedTargetBoundTypesV2 { output, proof })
}
/// Publish only after full V2 admission and the original sticky terminal check.
pub fn publish_target_bound_types_with_work_v2(
    finalized: FinalizedTargetBoundTypesV2,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV2, SourceTypeRenderErrorV1> {
    let FinalizedTargetBoundTypesV2 { output, proof } = finalized;
    let output = publish_target_bound_types_with_work_v1(output, owner)?;
    Ok(TargetBoundTypesV2 { output, proof })
}
