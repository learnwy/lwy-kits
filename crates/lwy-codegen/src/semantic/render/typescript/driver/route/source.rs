//! Original controlled-source entries retain the caller's real attempt and Range.
use super::policy::*;
use crate::semantic::render::typescript::driver::engine::ordinary;
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_resource::*, validate::*,
};

pub fn render_typescript_source_types_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.control, None)?;
    owner.check(request, Some(&options.control))?;
    dialect(request, &mut owner)?;
    ordinary::source(request, options, validation, &mut owner)
}

pub fn render_typescript_source_range_types_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetRenderOptionsV1<'_>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    let request = range.read(&options.control)?.request();
    let mut owner = SourceTargetWorkV1::new(request, &options.control, Some(range))?;
    owner.check(request, Some(&options.control))?;
    owner.check_source_range(range)?;
    let inputs = owner.range_inputs()?.expect("checked Range attachment");
    dialect(request, &mut owner)?;
    ordinary::source(request, options, inputs.validation, &mut owner)
}
