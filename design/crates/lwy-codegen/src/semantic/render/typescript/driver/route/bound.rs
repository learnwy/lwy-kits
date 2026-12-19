//! Structural bound routes prepare and finalize complete canonical plans without body claims.
use super::policy::*;
use crate::semantic::render::typescript::driver::engine::ordinary as run;
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_binding_plan::*, target_resource::*,
    validate::*,
};

/// Emit and finally admit a complete structural TypeScript bound package.
pub fn render_typescript_bound_v1(
    request: &TypeEmissionRequest,
    options: &TargetBoundRenderOptionsV1<'_>,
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
        run::bound(request, options, validation, &mut owner)
    })())
}
/// Emit a structural Range bound package on the imported original Range budget.
pub fn render_typescript_range_bound_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetBoundRenderOptionsV1<'_>,
) -> Result<TargetBoundTypesV1, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    structural((|| {
        let mut owner = SourceTargetWorkV1::from_structural_range(range, &control)?;
        let request = owner.request();
        dialect(request, &mut owner)?;
        run::bound(
            request,
            options,
            owner
                .range_inputs()?
                .expect("structural Range attachment")
                .validation,
            &mut owner,
        )
    })())
}
/// Start one source-controlled structural bound attempt.
pub fn render_typescript_source_types_bound_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.source.control, None)?;
    render_typescript_source_types_bound_with_work_v1(request, options, validation, &mut owner)
}
/// Compose structural bound emission with the caller's original work owner.
pub fn render_typescript_source_types_bound_with_work_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.source.control))?;
    crate::semantic::render::typescript::attempt::check_source_attempt(
        request,
        options,
        crate::semantic::render::typescript::attempt::SourceRoute::Ordinary,
        owner,
    )?;
    run::source_bound(request, options, validation, owner).map(TargetBoundTypesV1::into_source)
}
/// Start a source-controlled structural Range bound attempt.
pub fn render_typescript_source_range_types_bound_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let request = range.read(&options.source.control)?.request();
    let mut owner = SourceTargetWorkV1::new(request, &options.source.control, Some(range))?;
    render_typescript_source_range_types_bound_with_work_v1(range, options, &mut owner)
}
/// Compose Range emission without rebuilding an attachment or resetting spent work.
pub fn render_typescript_source_range_types_bound_with_work_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.check(request, Some(&options.source.control))?;
    owner.check_source_range(range)?;
    let inputs = owner.range_inputs()?.expect("checked Range attachment");
    crate::semantic::render::typescript::attempt::check_source_attempt(
        request,
        options,
        crate::semantic::render::typescript::attempt::SourceRoute::Range(range),
        owner,
    )?;
    run::source_bound(request, options, inputs.validation, owner)
        .map(TargetBoundTypesV1::into_source)
}
