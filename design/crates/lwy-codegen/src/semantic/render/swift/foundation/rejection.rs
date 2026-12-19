//! Static target diagnostics; no source bytes or machine-local paths escape.
use crate::semantic::{graph::OriginId, target_resource::TargetResourceReadErrorV1, validate::*};

pub(in crate::semantic::render::swift) enum PreparedError {
    Resource(TargetResourceReadErrorV1),
    Rejected(RenderRejected),
}
impl From<TargetResourceReadErrorV1> for PreparedError {
    fn from(error: TargetResourceReadErrorV1) -> Self {
        Self::Resource(error)
    }
}
impl From<RenderRejected> for PreparedError {
    fn from(error: RenderRejected) -> Self {
        Self::Rejected(error)
    }
}
pub(in crate::semantic::render::swift) fn prepared(error: PreparedError) -> RenderRejected {
    match error {
        PreparedError::Resource(error) => resource(error),
        PreparedError::Rejected(error) => error,
    }
}

pub(in crate::semantic::render::swift) fn missing(
    port: &'static str,
    origin: Option<OriginId>,
) -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::MissingHelper,
        issue: ValidationIssue::Helper,
        diagnostics: vec![RenderDiagnostic {
            code: "render.swift.public_port".into(),
            severity: Severity::Error,
            message: port.into(),
            origin,
            related: vec![],
        }],
    }
}

pub(in crate::semantic::render::swift) fn incomplete(
    operation: &'static str,
    origin: Option<OriginId>,
) -> RenderRejected {
    let mut error = missing(operation, origin);
    error.code = RenderRejectCode::ContractMismatch;
    error.issue = ValidationIssue::Kind;
    error.diagnostics[0].code = "render.swift.emission_incomplete".into();
    error
}

pub(in crate::semantic::render::swift) fn resource(
    error: TargetResourceReadErrorV1,
) -> RenderRejected {
    use TargetResourceReadErrorV1 as E;
    let (code, issue) = match error {
        E::Limit => (RenderRejectCode::Limit, ValidationIssue::Steps),
        E::GraphInvalid | E::MissingReference | E::DuplicateKey => {
            (RenderRejectCode::GraphInvalid, ValidationIssue::Kind)
        }
        E::SymbolMismatch => (RenderRejectCode::ContractMismatch, ValidationIssue::Symbol),
        _ => (
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Identity,
        ),
    };
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: "render.swift.contract".into(),
            severity: Severity::Error,
            message: "Swift output does not satisfy the selected public contract".into(),
            origin: None,
            related: vec![],
        }],
    }
}
