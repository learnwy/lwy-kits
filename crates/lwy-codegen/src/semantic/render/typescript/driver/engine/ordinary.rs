//! One original-owner preparation, emission, retained assembly and publication path.
use crate::semantic::render::typescript::{attempt, completion, package};
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_binding_plan::*, target_resource::*,
    validate::*,
};

pub(in crate::semantic::render::typescript::driver) fn bound(
    request: &TypeEmissionRequest,
    options: &TargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let context = TargetBindingPreContextV1 {
        internal_hasher: options.internal_hasher,
        request,
        structural: options.structural,
        binding: options.binding,
        resource_inputs: options.resource_inputs,
        validation,
        facts: options.binding_input.facts,
        artifact_path: options.binding_input.artifact_path,
    };
    finish(&context, options.binding_input.plan, owner)
}
pub(in crate::semantic::render::typescript::driver) fn source_bound(
    request: &TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    // The public sibling has already checked the original control before all work.
    let context = TargetBindingPreContextV1 {
        internal_hasher: options.source.internal_hasher,
        request,
        structural: options.source.structural,
        binding: options.source.binding,
        resource_inputs: options.source.resource_inputs,
        validation,
        facts: options.binding_input.facts,
        artifact_path: options.binding_input.artifact_path,
    };
    finish(&context, options.binding_input.plan, owner)
}
fn finish(
    context: &TargetBindingPreContextV1<'_>,
    candidate: &TargetBindingPlanV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(context.request, None)?;
    let prepared = attempt::prepare_binding(context, candidate, owner)?;
    let emission = package::bound(&prepared, context, owner)?;
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: context.internal_hasher,
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
    };
    completion::finish(
        prepared,
        emission.output,
        emission.bindings,
        &options,
        context.validation,
        owner,
    )
}
pub(in crate::semantic::render::typescript::driver) fn source(
    request: &TypeEmissionRequest,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.control))?;
    let assembly = TargetTypeAssemblyOptionsV1 {
        internal_hasher: options.internal_hasher,
        structural: options.structural,
        binding: options.binding,
        resource_inputs: options.resource_inputs,
    };
    let prepared = prepare_target_type_view_with_work_v1(request, &assembly, validation, owner)?;
    let emission = package::source(&prepared, &assembly, owner)?;
    let (types, projection) = emission.read();
    let result = assemble_source_target_types_with_work_v1(
        request, types, projection, options, validation, owner,
    )?;
    drop(emission);
    drop(prepared);
    owner.poll()?;
    Ok(result)
}
