//! Structural entries use Continue; source entries keep the actual caller's control.
use crate::semantic::{
    render_control::*,
    request::{Dialect, TypeEmissionRequest},
    target_resource::SourceTargetWorkV1,
    validate::*,
};
pub(in crate::semantic::render::typescript::driver) struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
pub(in crate::semantic::render::typescript::driver) fn rejected(
    code: RenderRejectCode,
    issue: ValidationIssue,
) -> RenderRejected {
    RenderRejected {
        code,
        issue,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript::driver) fn structural<T>(
    value: Result<T, SourceTypeRenderErrorV1>,
) -> Result<T, RenderRejected> {
    value.map_err(|error| match error {
        SourceTypeRenderErrorV1::Rejected(error) => error,
        // Continue has no external terminal state. Do not turn an unexpected
        // contract contradiction into Limit or a successful partial output.
        SourceTypeRenderErrorV1::Cancelled | SourceTypeRenderErrorV1::Invalidated => rejected(
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Identity,
        ),
    })
}
pub(in crate::semantic::render::typescript::driver) fn dialect(
    request: &TypeEmissionRequest,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    owner.unit()?;
    if request.dialect != Dialect::TypeScript {
        return owner.reject(rejected(
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Identity,
        ));
    }
    owner.poll()
}
