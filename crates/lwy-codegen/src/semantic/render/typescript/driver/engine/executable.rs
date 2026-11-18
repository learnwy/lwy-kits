//! The executable routes always prepare, emit, match and publish the generated profile.
use crate::semantic::render::typescript::{attempt, generated_completion, package};
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_binding_plan::*, target_resource::*,
    validate::*,
};

pub(in crate::semantic::render::typescript::driver) fn bound<'a>(
    request: &'a TypeEmissionRequest,
    options: &TargetBoundRenderOptionsV1<'a>,
    validation: &'a RenderValidationContext,
    body: &'a GeneratedBodyPreInputsV1<'a>,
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
    finish(&context, options.binding_input.plan, body, owner)
}
pub(in crate::semantic::render::typescript::driver) fn source_bound<'a>(
    request: &'a TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'a>,
    validation: &'a RenderValidationContext,
    body: &'a GeneratedBodyPreInputsV1<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.source.control))?;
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
    finish(&context, options.binding_input.plan, body, owner)
}
pub(in crate::semantic::render::typescript::driver) fn source_bound_with_expectation<'a, T, E>(
    request: &'a TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'a>,
    validation: &'a RenderValidationContext,
    body: &'a GeneratedBodyPreInputsV1<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
    compose: impl FnOnce(
        &PreparedTargetBindingV1<'_>,
        &PreparedTargetTypesV1,
        &FinalizedTargetBoundTypesV1,
        &[CodecProgramFunctionSpanV1],
        &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<T, E>,
) -> Result<(TargetBoundTypesV1, T), SourceExpectationErrorV1<E>> {
    owner.check(request, Some(&options.source.control))?;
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
    let prepared =
        attempt::prepare_generated_binding(&context, options.binding_input.plan, body, owner)?;
    let emission = package::generated(&prepared, &context, body, owner)?;
    let assembly_options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: context.internal_hasher,
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
    };
    generated_completion::finish_with_expectation(
        prepared,
        emission.output,
        emission.factories,
        emission.codec_functions,
        body,
        &assembly_options,
        validation,
        owner,
        compose,
    )
}
fn finish<'a>(
    context: &'a TargetBindingPreContextV1<'a>,
    candidate: &TargetBindingPlanV1,
    body: &'a GeneratedBodyPreInputsV1<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(context.request, None)?;
    let prepared = attempt::prepare_generated_binding(context, candidate, body, owner)?;
    let emission = package::generated(&prepared, context, body, owner)?;
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: context.internal_hasher,
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
    };
    generated_completion::finish(
        prepared,
        emission.output,
        emission.factories,
        body,
        &options,
        context.validation,
        owner,
    )
}
