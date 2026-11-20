//! Additive binding errors never extend a frozen resource or renderer error set.
use crate::semantic::{graph::OriginId, target_resource::TargetResourceReadErrorV1, validate::*};
/// Failure of neutral binding validation or admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetBindingReadErrorV1 {
    /// Existing strict Wire or resource association failure, preserved exactly.
    Resource(TargetResourceReadErrorV1),
    /// Total catalogue/disposition differs from independently supplied inputs.
    IndexMismatch,
    /// Concrete source/helper/signature relation differs.
    SignatureMismatch,
    /// Required finite semantic relation differs.
    IdentityMismatch,
    /// Qualified operational summary requires another convention.
    ConventionMismatch,
    /// Typed role/channel/control set differs.
    ControlMismatch,
    /// Full transformed target namespace contains a collision.
    NameCollision,
}
impl From<TargetResourceReadErrorV1> for TargetBindingReadErrorV1 {
    fn from(value: TargetResourceReadErrorV1) -> Self {
        Self::Resource(value)
    }
}
impl std::fmt::Display for TargetBindingReadErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "target binding rejected: {self:?}")
    }
}
impl std::error::Error for TargetBindingReadErrorV1 {}
pub(in crate::semantic::target_binding_plan) fn rejected(
    error: TargetBindingReadErrorV1,
) -> RenderRejected {
    diagnostic(error, None, Vec::new())
}
pub(in crate::semantic::target_binding_plan) fn diagnostic(
    error: TargetBindingReadErrorV1,
    origin: Option<OriginId>,
    related: Vec<OriginId>,
) -> RenderRejected {
    use TargetResourceReadErrorV1 as R;
    let code = match error {
        TargetBindingReadErrorV1::Resource(R::Limit) => RenderRejectCode::Limit,
        TargetBindingReadErrorV1::Resource(
            R::GraphInvalid | R::MissingReference | R::DuplicateKey,
        ) => RenderRejectCode::GraphInvalid,
        TargetBindingReadErrorV1::NameCollision => RenderRejectCode::NameCollision,
        _ => RenderRejectCode::ContractMismatch,
    };
    RenderRejected {
        code,
        issue: ValidationIssue::Identity,
        diagnostics: vec![RenderDiagnostic {
            code: "render.binding".into(),
            severity: Severity::Error,
            message: "Neutral binding contract rejected".into(),
            origin,
            related,
        }],
    }
}
