//! Original bare structural routes; controlled-source siblings live in source.rs.
use super::policy::*;
use crate::semantic::render::typescript::driver::engine::executable as run;
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_resource::*, target_types::*,
    validate::*,
};

/// Emit the TypeScript structural type/API package; this is not Source authority.
pub fn render_typescript_v1(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
) -> Result<TargetTypesV1, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    structural((|| {
        let mut owner = SourceTargetWorkV1::new(request, &control, None)?;
        dialect(request, &mut owner)?;
        run::structural(request, options, validation, &mut owner)
    })())
}
/// Emit an already validated structural Range request, importing its spent work once.
pub fn render_typescript_range_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetRenderOptionsV1,
) -> Result<TargetTypesV1, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    structural((|| {
        let mut owner = SourceTargetWorkV1::from_structural_range(range, &control)?;
        let request = owner.request();
        dialect(request, &mut owner)?;
        run::structural(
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
