//! S6–S7 consumes actual output associations; no provisional output is published.
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::{
        BindingArtifactInputV1, FinalizedTargetBoundTypesV1, PreparedTargetBindingV1,
        finalize_target_bound_types_with_work_v1,
    },
    target_resource::{
        SourceTargetWorkV1, TargetResourceProjectionV1, TargetTypeAssemblyOptionsV1,
        prepare_target_types_with_work_v1,
    },
    target_types::TargetTypesV1,
    validate::RenderValidationContext,
};
/// The caller keeps actual emission IR alive while final admission borrows its
/// records. It must dispose that IR and preparation before S8 publication.
pub(in crate::semantic::render::typescript) fn retain_and_finalize(
    prepared: &PreparedTargetBindingV1<'_>,
    emitted: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    records: &[BindingArtifactInputV1<'_>],
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<FinalizedTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.poll()?;
    let request = owner.request();
    let assembly = prepare_target_types_with_work_v1(
        request, emitted, projection, options, validation, owner,
    )?;
    let finalized = finalize_target_bound_types_with_work_v1(prepared, &assembly, records, owner)?;
    // The retained resource/API is discarded through its shared pre-admitted
    // iterative cleanup owner. Only unreadable finalized metadata survives.
    drop(assembly);
    owner.poll()?;
    Ok(finalized)
}
