//! Entry guards run before any emission/preparation and never replace the work owner.
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    request::{Dialect, TypeEmissionRequest},
    target_binding_plan::SourceTargetBoundRenderOptionsV1,
    target_resource::{SourceTargetWorkV1, SourceValidatedRangeRequestV1},
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
/// Distinct source entry routes retain exact Range attachment identity.
pub(in crate::semantic::render::typescript) enum SourceRoute<'a> {
    Ordinary,
    Range(&'a SourceValidatedRangeRequestV1<'a>),
}
pub(in crate::semantic::render::typescript) fn check_source_attempt(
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
pub(in crate::semantic::render::typescript) fn source_binding_context<'a>(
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
pub(in crate::semantic::render::typescript) fn prepare_binding<'a>(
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

/// S1 performs the supplied shared semantic checks under the original attempt.
/// The renderer must next validate its original-graph operation obligations,
/// before namespace reservation and any actual source emission.
pub(in crate::semantic::render::typescript) fn prepare_generated_binding<'a>(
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
    super::super::operation_obligations::check(context.request, body.definitions, owner)?;
    Ok(prepared)
}

/// Prepare the distinct V2 ABI and its complete original operation obligations.
pub(in crate::semantic::render::typescript) fn prepare_generated_binding_v2<'a>(
    context: &'a crate::semantic::target_binding_plan::TargetBindingPreContextV1<'a>,
    candidate: &crate::semantic::target_binding_plan::TargetBindingPlanV1,
    body: &crate::semantic::target_binding_plan::GeneratedBodyPreInputsV2<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<
    crate::semantic::target_binding_plan::PreparedTargetBindingV1<'a>,
    SourceTypeRenderErrorV1,
> {
    let prepared = prepare_binding(context, candidate, owner)?;
    prepared.validate_generated_pre_inputs_with_work_v2(body, owner)?;
    super::super::operation_obligations::check_v2(context.request, body.definitions, owner)?;
    Ok(prepared)
}
