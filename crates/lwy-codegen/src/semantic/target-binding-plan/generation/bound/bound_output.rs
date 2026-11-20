//! Final aggregate ownership and original-work publication; no public constructor.
use super::super::super::*;
use crate::semantic::target_resource::wire::closed_wire::{Cleanup, Wire};
use crate::semantic::{render_control::*, target_resource::*, target_types::*};
/// Finally admitted structural metadata, retaining the complete finite file set.
pub struct TargetBoundTypesV1 {
    pub(in crate::semantic::target_binding_plan) types: Option<TargetTypesV1>,
    pub(in crate::semantic::target_binding_plan) binding: TargetRequestBindingV1,
    pub(in crate::semantic::target_binding_plan) plan: ResolvedTargetBindingPlanV1,
    pub(in crate::semantic::target_binding_plan) cleanup: Cleanup,
    pub(in crate::semantic::target_binding_plan) body_links: Vec<GeneratedBodyLinkV1>,
}
impl TargetBoundTypesV1 {
    /// Complete ordinary types/API plus binding/helper/resource artifacts.
    pub fn types(&self) -> &TargetTypesV1 {
        if let Some(output) = self.plan.shared_output() {
            return output.types();
        }
        self.types.as_ref().expect("live bound output")
    }
    /// Attempt identity metadata, never source checking authority.
    pub fn binding(&self) -> &TargetRequestBindingV1 {
        &self.binding
    }
    /// Canonical finally admitted neutral plan.
    pub fn plan(&self) -> &TargetBindingPlanV1 {
        self.plan.plan()
    }
    /// Complete admitted factory/body associations; empty for structural profiles.
    /// These records do not grant compiled, loaded or Source execution authority.
    pub fn body_links(&self) -> &[GeneratedBodyLinkV1] {
        &self.body_links
    }
    /// Source entry wrapping adds no traversal, probe retention or fresh budget.
    pub(crate) fn into_source(self) -> SourceTargetBoundTypesV1 {
        SourceTargetBoundTypesV1 { output: self }
    }
}
impl Drop for TargetBoundTypesV1 {
    fn drop(&mut self) {
        if let Some(types) = self.types.take() {
            types.api.discard(&mut self.cleanup);
            drop(types.rendered);
        }
    }
}
/// Source-controlled final output retaining a sticky terminal guard without a callback.
pub struct SourceTargetBoundTypesV1 {
    output: TargetBoundTypesV1,
}
impl SourceTargetBoundTypesV1 {
    /// Check current control and the first retained stop before borrowing output.
    pub fn read<'s>(
        &'s self,
        control: &SourceRenderControlV1<'_>,
    ) -> Result<&'s TargetBoundTypesV1, SourceTypeRenderErrorV1> {
        self.output.plan.read(control)?;
        Ok(&self.output)
    }
}
/// Admitted but unpublished aggregate, bound to the original ledger identity.
pub struct FinalizedTargetBoundTypesV1 {
    pub(in crate::semantic::target_binding_plan) output: TargetBoundTypesV1,
    pub(in crate::semantic::target_binding_plan) identity: WorkIdentity,
}
impl FinalizedTargetBoundTypesV1 {
    /// Borrow final structural associations only under the original live work owner.
    /// The returned metadata does not establish loaded code or Source authority.
    pub fn read_with_work<'a>(
        &'a self,
        assembly: &PreparedTargetTypesV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'a TargetBoundTypesV1, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        let prepared = assembly.read_with_work(owner)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                if !k.equal(self.output.binding(), prepared.resource.binding())? {
                    return Err(TargetResourceReadErrorV1::RequestMismatch);
                }
                if self
                    .output
                    .plan
                    .shared_output()
                    .is_some_and(|output| assembly.shares_output(output))
                {
                    // The validated bytes and metadata have one immutable allocation.
                    k.unit()?;
                    return Ok(());
                }
                let artifact = prepared.resource_artifact;
                let file = k
                    .find(
                        &self.output.types().rendered.files,
                        &artifact.path,
                        |file| &file.path,
                    )?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let original = k
                    .find(&prepared.types.rendered.files, &artifact.path, |file| {
                        &file.path
                    })?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                if file.kind != artifact.kind
                    || file.bytes.len() as u64 != artifact.bytes
                    || !k.equal(&file.content, &artifact.content)?
                    || !k.equal(&file.media_type, &artifact.media_type)?
                    || !k.equal(&file.origin_ids, &artifact.origin_ids)?
                    || !k.compare_bytes(&file.bytes, &original.bytes)?.is_eq()
                {
                    return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                }
                Ok(())
            },
            |error| super::super::super::error::rejected(error.into()),
        )?;
        Ok(&self.output)
    }
}
/// Consume only after temporary preparation/IR owners are disposed. Nothing retains
/// the private work identity after the original owner's final publication poll.
pub(crate) fn publish_target_bound_types_with_work_v1(
    finalized: FinalizedTargetBoundTypesV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check_identity(&finalized.identity)?;
    let FinalizedTargetBoundTypesV1 { output, identity } = finalized;
    drop(identity);
    owner.poll()?;
    Ok(output)
}
