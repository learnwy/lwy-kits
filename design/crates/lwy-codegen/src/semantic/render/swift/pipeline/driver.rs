//! Sixteen public routes retain their exact structural/source/binding meaning.
use super::{completion, rejection};
use crate::semantic::{
    render_control::*, request::*, target_binding_plan::*, target_resource::*, target_types::*,
    validate::*,
};

struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn structural<T>(
    run: impl FnOnce(&SourceRenderControlV1<'_>) -> Result<T, SourceTypeRenderErrorV1>,
) -> Result<T, RenderRejected> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    run(&control).map_err(|error| match error {
        SourceTypeRenderErrorV1::Rejected(error) => error,
        SourceTypeRenderErrorV1::Cancelled | SourceTypeRenderErrorV1::Invalidated => {
            rejection::resource(TargetResourceReadErrorV1::RequestMismatch)
        }
    })
}

/// Render ordinary Swift structural values; this does not confer Source authority.
pub fn render_swift_v1(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
) -> Result<TargetTypesV1, RenderRejected> {
    structural(|control| {
        let mut owner = SourceTargetWorkV1::new(request, control, None)?;
        let result = completion::ordinary(request, options, validation, &mut owner)?;
        owner.poll()?;
        Ok(result)
    })
}
/// Render an admitted ordinary Range request, importing prior work once.
pub fn render_swift_range_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetRenderOptionsV1,
) -> Result<TargetTypesV1, RenderRejected> {
    structural(|control| {
        let mut owner = SourceTargetWorkV1::from_structural_range(range, control)?;
        let input = owner.range_inputs()?.ok_or_else(|| {
            SourceTypeRenderErrorV1::Rejected(rejection::resource(
                TargetResourceReadErrorV1::RangeMismatch,
            ))
        })?;
        let result = completion::ordinary(input.request, options, input.validation, &mut owner)?;
        owner.poll()?;
        Ok(result)
    })
}
/// Render with source-control provenance and a complete independently bound resource.
pub fn render_swift_source_types_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.control, None)?;
    completion::source(request, options, validation, &mut owner)
}
/// Keep actual Swift declarations and their validated operation spans on the
/// original attempt for LANG's checked body writer. This does not admit a Source image.
pub fn prepare_swift_source_declarations_with_work_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
    completion::prepare_declarations(request, options, validation, owner)
}

/// Render with the exact original controlled Range attachment.
pub fn render_swift_source_range_types_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetRenderOptionsV1<'_>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    let request = range.read(&options.control)?.request();
    let mut owner = SourceTargetWorkV1::new(request, &options.control, Some(range))?;
    owner.check_source_range(range)?;
    let input = owner.range_inputs()?.ok_or_else(|| {
        SourceTypeRenderErrorV1::Rejected(rejection::resource(
            TargetResourceReadErrorV1::RangeMismatch,
        ))
    })?;
    completion::source(input.request, options, input.validation, &mut owner)
}

fn ordinary_bound(
    request: &TypeEmissionRequest,
    options: &TargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    body: Option<&GeneratedBodyPreInputsV1<'_>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let context = TargetBindingPreContextV1 {
        request,
        structural: options.structural,
        binding: options.binding,
        resource_inputs: options.resource_inputs,
        internal_hasher: options.internal_hasher,
        validation,
        facts: options.binding_input.facts,
        artifact_path: options.binding_input.artifact_path,
    };
    completion::bound(&context, options.binding_input.plan, body, owner)
}
fn controlled_bound(
    request: &TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    body: Option<&GeneratedBodyPreInputsV1<'_>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.source.control))?;
    let context = TargetBindingPreContextV1 {
        request,
        structural: options.source.structural,
        binding: options.source.binding,
        resource_inputs: options.source.resource_inputs,
        internal_hasher: options.source.internal_hasher,
        validation,
        facts: options.binding_input.facts,
        artifact_path: options.binding_input.artifact_path,
    };
    completion::bound(&context, options.binding_input.plan, body, owner)
        .map(TargetBoundTypesV1::into_source)
}

/// Render and finally admit an ordinary structural binding plan; body links remain empty.
pub fn render_swift_bound_v1(
    request: &TypeEmissionRequest,
    options: &TargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<TargetBoundTypesV1, RenderRejected> {
    structural(|control| {
        let mut owner = SourceTargetWorkV1::new(request, control, None)?;
        ordinary_bound(request, options, validation, None, &mut owner)
    })
}
/// Render an admitted ordinary Range binding on its imported original allowance.
pub fn render_swift_range_bound_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetBoundRenderOptionsV1<'_>,
) -> Result<TargetBoundTypesV1, RenderRejected> {
    structural(|control| {
        let mut owner = SourceTargetWorkV1::from_structural_range(range, control)?;
        let input = owner.range_inputs()?.ok_or_else(|| {
            SourceTypeRenderErrorV1::Rejected(rejection::resource(
                TargetResourceReadErrorV1::RangeMismatch,
            ))
        })?;
        ordinary_bound(input.request, options, input.validation, None, &mut owner)
    })
}
/// Render source-controlled ordinary binding with one original owner.
pub fn render_swift_source_types_bound_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.source.control, None)?;
    render_swift_source_types_bound_with_work_v1(request, options, validation, &mut owner)
}
/// Compose ordinary binding on the exact caller's request/control/work attempt.
pub fn render_swift_source_types_bound_with_work_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    controlled_bound(request, options, validation, None, owner)
}
/// Render source-controlled ordinary Range binding, importing Range work once.
pub fn render_swift_source_range_types_bound_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let request = range.read(&options.source.control)?.request();
    let mut owner = SourceTargetWorkV1::new(request, &options.source.control, Some(range))?;
    render_swift_source_range_types_bound_with_work_v1(range, options, &mut owner)
}
/// Compose on the exact Range attachment; equal but distinct inputs are rejected.
pub fn render_swift_source_range_types_bound_with_work_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(owner.request(), Some(&options.source.control))?;
    owner.check_source_range(range)?;
    let input = owner.range_inputs()?.ok_or_else(|| {
        SourceTypeRenderErrorV1::Rejected(rejection::resource(
            TargetResourceReadErrorV1::RangeMismatch,
        ))
    })?;
    controlled_bound(input.request, options, input.validation, None, owner)
}

/// Render a selected executable factory; unavailable public APP ports reject emission.
pub fn render_swift_generated_bound_v1(
    request: &TypeEmissionRequest,
    options: &TargetGeneratedBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<TargetBoundTypesV1, RenderRejected> {
    structural(|control| {
        let mut owner = SourceTargetWorkV1::new(request, control, None)?;
        ordinary_bound(
            request,
            options.bound,
            validation,
            Some(options.body),
            &mut owner,
        )
    })
}
/// Render selected executable Range factory inputs under the imported original work.
pub fn render_swift_range_generated_bound_v1(
    range: &ValidatedRangeRequestV1<'_>,
    options: &TargetGeneratedBoundRenderOptionsV1<'_>,
) -> Result<TargetBoundTypesV1, RenderRejected> {
    structural(|control| {
        let mut owner = SourceTargetWorkV1::from_structural_range(range, control)?;
        let input = owner.range_inputs()?.ok_or_else(|| {
            SourceTypeRenderErrorV1::Rejected(rejection::resource(
                TargetResourceReadErrorV1::RangeMismatch,
            ))
        })?;
        ordinary_bound(
            input.request,
            options.bound,
            input.validation,
            Some(options.body),
            &mut owner,
        )
    })
}
/// Render controlled generated inputs without falling back to an ordinary product.
pub fn render_swift_source_types_generated_bound_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.bound.source.control, None)?;
    render_swift_source_types_generated_bound_with_work_v1(request, options, validation, &mut owner)
}
/// Compose generated inputs on the exact original control and work owner.
pub fn render_swift_source_types_generated_bound_with_work_v1(
    request: &TypeEmissionRequest,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    controlled_bound(
        request,
        options.bound,
        validation,
        Some(options.body),
        owner,
    )
}
/// Render a controlled executable Range factory with one attached owner.
pub fn render_swift_source_range_types_generated_bound_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    let request = range.read(&options.bound.source.control)?.request();
    let mut owner = SourceTargetWorkV1::new(request, &options.bound.source.control, Some(range))?;
    render_swift_source_range_types_generated_bound_with_work_v1(range, options, &mut owner)
}
/// Compose generated Range inputs only on the exact attached owner and control.
pub fn render_swift_source_range_types_generated_bound_with_work_v1(
    range: &SourceValidatedRangeRequestV1<'_>,
    options: &SourceTargetGeneratedBoundRenderOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check(owner.request(), Some(&options.bound.source.control))?;
    owner.check_source_range(range)?;
    let input = owner.range_inputs()?.ok_or_else(|| {
        SourceTypeRenderErrorV1::Rejected(rejection::resource(
            TargetResourceReadErrorV1::RangeMismatch,
        ))
    })?;
    controlled_bound(
        input.request,
        options.bound,
        input.validation,
        Some(options.body),
        owner,
    )
}
