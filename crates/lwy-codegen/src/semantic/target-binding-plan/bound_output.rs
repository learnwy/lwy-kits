//! Final aggregate ownership and original-work publication; no public constructor.
use super::*;
use crate::semantic::target_resource::closed_wire::{Cleanup, Wire};
use crate::semantic::{render_control::*, target_resource::*, target_types::*};
/// Finally admitted structural metadata, retaining the complete finite file set.
pub struct TargetBoundTypesV1 {
    pub(super) types: Option<TargetTypesV1>,
    pub(super) binding: TargetRequestBindingV1,
    pub(super) plan: ResolvedTargetBindingPlanV1,
    pub(super) cleanup: Cleanup,
    pub(super) body_links: Vec<GeneratedBodyLinkV1>,
}
impl TargetBoundTypesV1 {
    /// Complete ordinary types/API plus binding/helper/resource artifacts.
    pub fn types(&self) -> &TargetTypesV1 {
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
    pub(super) output: TargetBoundTypesV1,
    pub(super) identity: WorkIdentity,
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
