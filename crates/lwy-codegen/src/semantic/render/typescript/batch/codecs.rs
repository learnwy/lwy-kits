//! Codec descriptors come from the shared planner on the original prepared Kernel.
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        CodecProjectionV1, PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1,
        plan_codec_projection_with_kernel_v1,
    },
    validate::{RenderDiagnostic, RenderRejectCode, RenderRejected, Severity, ValidationIssue},
};
fn rejected(error: TargetResourceReadErrorV1) -> RenderRejected {
    use TargetResourceReadErrorV1 as E;
    let (code, issue) = match error {
        E::Limit => (RenderRejectCode::Limit, ValidationIssue::Steps),
        E::MissingReference | E::GraphInvalid | E::DuplicateKey => {
            (RenderRejectCode::GraphInvalid, ValidationIssue::Codec)
        }
        _ => (RenderRejectCode::ContractMismatch, ValidationIssue::Codec),
    };
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: "render.typescript.codec".into(),
            severity: Severity::Error,
            message: "TypeScript codec projection rejected".into(),
            origin: None,
            related: vec![],
        }],
    }
}
pub(in crate::semantic::render::typescript) fn projections(
    view: &PreparedTargetTypeViewV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<CodecProjectionV1>, SourceTypeRenderErrorV1> {
    let range = owner.range_inputs()?;
    let bindings = range.as_ref().map_or(&[][..], |inputs| inputs.bindings);
    view.with_checked_metadata(
        owner,
        |request, _, _, k| {
            k.admit_items(request.codecs.len() as u64)
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            let mut plans = Vec::new();
            plans
                .try_reserve_exact(request.codecs.len())
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            for index in 0..request.codecs.len() {
                k.unit()?;
                let projection = {
                    #[cfg(test)]
                    let _planning = tests::Planning::enter();
                    plan_codec_projection_with_kernel_v1(request, bindings, index, k)
                }?;
                plans.push(projection);
            }
            Ok(plans)
        },
        rejected,
    )
}
#[cfg(test)]
mod tests;
