//! Binding declaration rejection keeps the established error family.
use crate::semantic::{target_resource::TargetResourceReadErrorV1 as E, validate::*};
pub(in crate::semantic::render::typescript) fn rejected(error: E) -> RenderRejected {
    RenderRejected {
        code: if error == E::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
