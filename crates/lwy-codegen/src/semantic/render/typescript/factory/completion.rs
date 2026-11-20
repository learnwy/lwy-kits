//! S6–S8 retain, fully admit, dispose staging owners, then publish once.
use super::super::output_owner::OutputOwner;
use crate::semantic::render::typescript::batch::binding_batch::BindingDeclarations;
use crate::semantic::render::typescript::support::finalization::retain_and_finalize;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::{
        PreparedTargetBindingV1, TargetBoundTypesV1, publish_target_bound_types_with_work_v1,
    },
    target_resource::{SourceTargetWorkV1, TargetTypeAssemblyOptionsV1},
    validate::*,
};
fn limit() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn finish(
    prepared: PreparedTargetBindingV1<'_>,
    output: OutputOwner,
    batches: Vec<BindingDeclarations<'_>>,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.poll()?;
    let mut count = 0usize;
    for batch in &batches {
        owner.unit()?;
        let Some(next) = count.checked_add(batch.declaration_count()) else {
            return owner.reject(limit());
        };
        count = next;
    }
    owner.admit_items(count as u64)?;
    let mut records = Vec::new();
    if records.try_reserve_exact(count).is_err() {
        return owner.reject(limit());
    }
    for batch in &batches {
        owner.unit()?;
        for record in batch.records(owner)? {
            owner.unit()?;
            records.push(record);
        }
    }
    let (types, projection) = output.read();
    let finalized = retain_and_finalize(
        &prepared, types, projection, &records, options, validation, owner,
    )?;
    drop(records);
    // Disposal uses only already-owned capacity. All provisional IR, actual
    // declaration facts and preparation owners are gone before publication.
    drop(batches);
    drop(output);
    drop(prepared);
    owner.poll()?;
    publish_target_bound_types_with_work_v1(finalized, owner)
}
