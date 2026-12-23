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
