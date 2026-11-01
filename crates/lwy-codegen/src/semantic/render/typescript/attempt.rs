//! Entry guards run before any emission/preparation and never replace the work owner.
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    request::{Dialect, TypeEmissionRequest},
    target_binding_plan::SourceTargetBoundRenderOptionsV1,
    target_resource::{SourceTargetWorkV1, SourceValidatedRangeRequestV1},
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
/// Distinct source entry routes retain exact Range attachment identity.
pub(super) enum SourceRoute<'a> {
    Ordinary,
    Range(&'a SourceValidatedRangeRequestV1<'a>),
}
pub(super) fn check_source_attempt(
    request: &TypeEmissionRequest,
    options: &SourceTargetBoundRenderOptionsV1<'_>,
    route: SourceRoute<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    // This must precede dialect checks, graph visits, copies and preparation.
    owner.check(request, Some(&options.source.control))?;
    match route {
        SourceRoute::Ordinary => {
            if owner.range_inputs()?.is_some() {
                return owner.reject(mismatch());
            }
        }
        SourceRoute::Range(range) => owner.check_source_range(range)?,
    }
    owner.unit()?;
    if request.dialect != Dialect::TypeScript {
        return owner.reject(mismatch());
    }
    owner.poll()
}
fn mismatch() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Identity,
        diagnostics: vec![],
    }
}

/// Build only borrowed preparation metadata after the original S0 guard.
/// The caller stores this context through preparation, finalization and disposal.
pub(super) fn source_binding_context<'a>(
    request: &'a TypeEmissionRequest,
    options: &'a SourceTargetBoundRenderOptionsV1<'a>,
    validation: &'a crate::semantic::validate::RenderValidationContext,
    route: SourceRoute<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<
    crate::semantic::target_binding_plan::TargetBindingPreContextV1<'a>,
    SourceTypeRenderErrorV1,
> {
    check_source_attempt(request, options, route, owner)?;
    for _ in 0..7 {
        owner.unit()?;
    }
    Ok(
        crate::semantic::target_binding_plan::TargetBindingPreContextV1 {
            internal_hasher: options.source.internal_hasher,
            request,
            structural: options.source.structural,
            binding: options.source.binding,
            resource_inputs: options.source.resource_inputs,
            validation,
            facts: options.binding_input.facts,
            artifact_path: options.binding_input.artifact_path,
        },
    )
}
/// S1–S3 uses the common owner, never a provisional resource or copied fact set.
pub(super) fn prepare_binding<'a>(
    context: &'a crate::semantic::target_binding_plan::TargetBindingPreContextV1<'a>,
    candidate: &crate::semantic::target_binding_plan::TargetBindingPlanV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<
    crate::semantic::target_binding_plan::PreparedTargetBindingV1<'a>,
    SourceTypeRenderErrorV1,
> {
    crate::semantic::target_binding_plan::prepare_target_binding_plan_with_work_v1(
        candidate, context, owner,
    )
}

/// The generated wrapper borrows the very same source options. The existing
/// S0 guard therefore sees the original control-containing object first.
pub(super) fn generated_source_binding_context<'a>(
    request: &'a TypeEmissionRequest,
    options: &'a crate::semantic::target_binding_plan::SourceTargetGeneratedBoundRenderOptionsV1<
        'a,
    >,
    validation: &'a crate::semantic::validate::RenderValidationContext,
    route: SourceRoute<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<
    crate::semantic::target_binding_plan::TargetBindingPreContextV1<'a>,
    SourceTypeRenderErrorV1,
> {
    source_binding_context(request, options.bound, validation, route, owner)
}

/// Range composition takes its request/validation from the already attached
/// original owner, after checking the original control and exact Range object.
/// It never calls Range.read with a new meter or rebuilds an attachment.
pub(super) fn generated_source_range_binding_context<'a, 'p>(
    range: &'a SourceValidatedRangeRequestV1<'a>,
    options: &'a crate::semantic::target_binding_plan::SourceTargetGeneratedBoundRenderOptionsV1<
        'a,
    >,
    owner: &mut SourceTargetWorkV1<'a, 'p>,
) -> Result<
    crate::semantic::target_binding_plan::TargetBindingPreContextV1<'a>,
    SourceTypeRenderErrorV1,
> {
    let request = owner.request();
    owner.check(request, Some(&options.bound.source.control))?;
    owner.check_source_range(range)?;
    let Some(inputs) = owner.range_inputs()? else {
        return owner.reject(mismatch());
    };
    source_binding_context(
        request,
        options.bound,
        inputs.validation,
        SourceRoute::Range(range),
        owner,
    )
}

/// S1 performs the supplied shared semantic checks under the original attempt.
/// The renderer must next validate its original-graph operation obligations,
/// before namespace reservation and any actual source emission.
pub(super) fn prepare_generated_binding<'a>(
    context: &'a crate::semantic::target_binding_plan::TargetBindingPreContextV1<'a>,
    candidate: &crate::semantic::target_binding_plan::TargetBindingPlanV1,
    body: &crate::semantic::target_binding_plan::GeneratedBodyPreInputsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<
    crate::semantic::target_binding_plan::PreparedTargetBindingV1<'a>,
    SourceTypeRenderErrorV1,
> {
    let prepared = prepare_binding(context, candidate, owner)?;
    prepared.validate_generated_pre_inputs_with_work_v1(body, owner)?;
    super::operation_obligations::check(context.request, body.definitions, owner)?;
    Ok(prepared)
}
