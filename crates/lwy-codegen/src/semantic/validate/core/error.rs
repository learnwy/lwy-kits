//! Typed failures shared by validators and emitter result checks.
use crate::semantic::graph::OriginId;
/// Normative renderer rejection classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderRejectCode {
    /// Malformed graph, identity or reference.
    GraphInvalid,
    /// Type or conversion is ineligible for the selected wire lane.
    UnsupportedCodec,
    /// Exact required helper contract/symbol is absent.
    MissingHelper,
    /// Duplicate or colliding names/symbols.
    NameCollision,
    /// Explicit admitted budget exceeded or invalid.
    Limit,
    /// Schema, revision, ABI or projected contract mismatch.
    ContractMismatch,
}
/// Specific structural failure, suitable for programmatic assertions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationIssue {
    /// Unsupported schema revision.
    Schema,
    /// Invalid digest/revision/package/symbol value.
    Identity,
    /// Duplicate graph-local definition.
    DuplicateType,
    /// Reference to an absent graph-local definition.
    DanglingType,
    /// Duplicate specialization identity or inconsistent generic arity.
    Specialization,
    /// Recursive cycle changes concrete arguments.
    ExpansiveRecursion,
    /// Recursive data has no finite constructor inhabitant.
    Unproductive,
    /// Invalid origin ID, revision, range or cyclic provenance.
    Origin,
    /// Invalid or duplicate field, case, tag or target name.
    Name,
    /// Illegal nullable/optional-wrapper structure.
    Presence,
    /// Invalid structural kind or declared derive.
    Kind,
    /// Invalid positive limits or node count.
    Limits,
    /// Structural work budget exhausted.
    Steps,
    /// Invalid native export signature/ABI.
    Export,
    /// Invalid/missing/conflicting helper revision or symbols.
    Helper,
    /// Wire-ineligible shape.
    Codec,
    /// Missing, extra or invalid module-owned private conversion.
    Conversion,
    /// Duplicate/missing/colliding emitted symbol.
    Symbol,
    /// New shape cannot be preserved in legacy model.
    LossyLegacy,
}
/// Source-neutral diagnostic severity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// Rejected operation.
    Error,
    /// Nonfatal warning.
    Warning,
    /// Informational diagnostic.
    Information,
    /// Suggested follow-up.
    Hint,
}
/// A renderer diagnostic projected by LOWER into source diagnostics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderDiagnostic {
    /// Stable diagnostic code.
    pub code: String,
    /// Severity.
    pub severity: Severity,
    /// Source-neutral explanation without raw source content.
    pub message: String,
    /// Primary origin, when valid.
    pub origin: Option<OriginId>,
    /// Related origins.
    pub related: Vec<OriginId>,
}
/// Rejection with a normative class and typed structural cause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderRejected {
    /// Normative failure branch.
    pub code: RenderRejectCode,
    /// Precise structural cause.
    pub issue: ValidationIssue,
    /// Source-neutral diagnostics.
    pub diagnostics: Vec<RenderDiagnostic>,
}
impl std::fmt::Display for RenderRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "renderer request rejected: {:?}/{:?}",
            self.code, self.issue
        )
    }
}
impl std::error::Error for RenderRejected {}
pub(crate) fn reject(
    code: RenderRejectCode,
    issue: ValidationIssue,
    origin: Option<OriginId>,
) -> RenderRejected {
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: format!("render.{issue:?}"),
            severity: Severity::Error,
            message: format!("Structural request violates {issue:?}"),
            origin,
            related: vec![],
        }],
    }
}
pub(crate) fn invalid(issue: ValidationIssue) -> RenderRejected {
    reject(RenderRejectCode::GraphInvalid, issue, None)
}
