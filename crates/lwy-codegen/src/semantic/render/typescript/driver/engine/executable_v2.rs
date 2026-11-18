//! Actual V2 producer and complete minor-3 finalization under the original Work.
use crate::semantic::render::typescript::{attempt, generated_completion_v2, package};
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_binding_plan::*, target_resource::*,
    validate::*,
};

/// Emit an executable V2 profile under the exact existing source attempt.
pub fn render_typescript_source_types_generated_bound_with_work_v2<'a>(
    request: &'a TypeEmissionRequest,
    options: &'a SourceTargetGeneratedBoundRenderOptionsV2<'a>,
    validation: &'a RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV2, SourceTypeRenderErrorV1> {
    render_typescript_source_types_generated_bound_with_expectation_v2(
        request,
        options,
        validation,
        owner,
        |_, _, _, _, _| Ok::<(), SourceTypeRenderErrorV1>(()),
    )
    .map(|(output, ())| output)
    .map_err(|error| match error {
        SourceExpectationErrorV1::Target(error) | SourceExpectationErrorV1::Expectation(error) => {
            error
        }
    })
}
/// Compose an independent original expectation before provisional owners are retired.
/// The callback may not retain a borrowed Work, assembly or run-local owner.
pub fn render_typescript_source_types_generated_bound_with_expectation_v2<'a, T, E>(
    request: &'a TypeEmissionRequest,
    options: &'a SourceTargetGeneratedBoundRenderOptionsV2<'a>,
    validation: &'a RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
    compose: impl FnOnce(
        &PreparedTargetBindingV1<'_>,
        &PreparedTargetTypesV1,
        &FinalizedTargetBoundTypesV2,
        &[CodecProgramFunctionSpanV1],
        &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<T, E>,
) -> Result<(SourceTargetBoundTypesV2, T), SourceExpectationErrorV1<E>> {
    let context = attempt::source_binding_context(
        request,
        options.bound,
        validation,
        attempt::SourceRoute::Ordinary,
        owner,
    )?;
    let prepared = attempt::prepare_generated_binding_v2(
        &context,
        options.bound.binding_input.plan,
        options.body,
        owner,
    )?;
    let emission = package::generated_v2(&prepared, &context, options.body, owner)?;
    let package::model::Emission {
        output,
        factories,
        codec_functions,
        codec_runtime,
        codec_imports,
        #[cfg(test)]
        bindings,
    } = emission;
    #[cfg(test)]
    drop(bindings);
    let Some(codec) = codec_runtime else {
        return owner
            .reject(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                issue: ValidationIssue::Symbol,
                diagnostics: vec![],
            })
            .map_err(Into::into);
    };
    let assembly = TargetTypeAssemblyOptionsV1 {
        internal_hasher: context.internal_hasher,
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
    };
    let (output, expected) = generated_completion_v2::finish_with_expectation(
        prepared,
        output,
        factories,
        codec_functions,
        options.body,
        codec,
        codec_imports,
        &assembly,
        validation,
        owner,
        compose,
    )?;
    Ok((output.into_source(), expected))
}
