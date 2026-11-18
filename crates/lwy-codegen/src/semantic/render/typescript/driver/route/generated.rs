//! Executable routes require the independent generated profile; no structural fallback.
use super::policy::*;
use crate::semantic::render::typescript::driver::engine::executable as run;
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_binding_plan::*, target_resource::*,
    validate::*,
};

/// Emit and admit every selected TypeScript factory/body association.
pub fn render_typescript_generated_bound_v1(
    request: &TypeEmissionRequest,
    options: &TargetGeneratedBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<TargetBoundTypesV1, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    structural((|| {
        let mut owner = SourceTargetWorkV1::new(request, &control, None)?;
        dialect(request, &mut owner)?;
        run::bound(request, options.bound, validation, options.body, &mut owner)
    })())
}
/// Emit executable Range factories using the one imported structural Range budget.
pub fn render_typescript_range_generated_bound_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetGeneratedBoundRenderOptionsV1<'_>,
) -> Result<TargetBoundTypesV1, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    structural((|| {
        let mut owner = SourceTargetWorkV1::from_structural_range(range, &control)?;
        let request = owner.request();
        let inputs = owner.range_inputs()?.expect("structural Range attachment");
        dialect(request, &mut owner)?;
        run::bound(
            request,
            options.bound,
            inputs.validation,
            options.body,
            &mut owner,
        )
    })())
}
/// Begin one executable source-controlled TypeScript attempt.
pub fn render_typescript_source_types_generated_bound_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.bound.source.control, None)?;
    render_typescript_source_types_generated_bound_with_work_v1(
        request, options, validation, &mut owner,
    )
}
/// Compose executable emission after the original exact request/control guard.
pub fn render_typescript_source_types_generated_bound_with_work_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.bound.source.control))?;
    crate::semantic::render::typescript::attempt::check_source_attempt(
        request,
        options.bound,
        crate::semantic::render::typescript::attempt::SourceRoute::Ordinary,
        owner,
    )?;
    run::source_bound(request, options.bound, validation, options.body, owner)
        .map(TargetBoundTypesV1::into_source)
}

/// Compose provisional owned expectation data under the same attempt before publication.
/// The callback must retain no borrowed preparation, source guard, Work or run-local owner.
/// Its independent owner must keep rollback reachable if a later target poll stops.
/// Returned data is not a Source issuer or loaded-code proof.
pub fn render_typescript_source_types_generated_bound_with_expectation_v1<'a, T, E>(
    request: &'a TypeEmissionRequest,
    options: &'a SourceTargetGeneratedBoundRenderOptionsV1<'a>,
    validation: &'a RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
    compose: impl FnOnce(
        &PreparedTargetBindingV1<'_>,
        &PreparedTargetTypesV1,
        &FinalizedTargetBoundTypesV1,
        &[CodecProgramFunctionSpanV1],
        &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<T, E>,
) -> Result<(SourceTargetBoundTypesV1, T), SourceExpectationErrorV1<E>> {
    owner.check(request, Some(&options.bound.source.control))?;
    crate::semantic::render::typescript::attempt::check_source_attempt(
        request,
        options.bound,
        crate::semantic::render::typescript::attempt::SourceRoute::Ordinary,
        owner,
    )?;
    let (output, expected) = run::source_bound_with_expectation(
        request,
        options.bound,
        validation,
        options.body,
        owner,
        compose,
    )?;
    Ok((output.into_source(), expected))
}
/// Begin an executable source Range attempt with its exact authenticated owner.
pub fn render_typescript_source_range_types_generated_bound_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let request = range.read(&options.bound.source.control)?.request();
    let mut owner = SourceTargetWorkV1::new(request, &options.bound.source.control, Some(range))?;
    render_typescript_source_range_types_generated_bound_with_work_v1(range, options, &mut owner)
}
/// Compose executable Range emission without creating a new work owner or attachment.
pub fn render_typescript_source_range_types_generated_bound_with_work_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.check(request, Some(&options.bound.source.control))?;
    owner.check_source_range(range)?;
    let inputs = owner.range_inputs()?.expect("checked Range attachment");
    crate::semantic::render::typescript::attempt::check_source_attempt(
        request,
        options.bound,
        crate::semantic::render::typescript::attempt::SourceRoute::Range(range),
        owner,
    )?;
    run::source_bound(
        request,
        options.bound,
        inputs.validation,
        options.body,
        owner,
    )
    .map(TargetBoundTypesV1::into_source)
}
