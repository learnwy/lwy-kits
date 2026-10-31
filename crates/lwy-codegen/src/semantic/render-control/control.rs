//! Neutral control has no compiler, runtime or process-state dependency.
use crate::semantic::validate::{
    RenderDiagnostic, RenderRejectCode, RenderRejected, Severity, ValidationIssue,
};

/// The state observed at one synchronous source-control poll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderControlStateV1 {
    /// The current generation may continue.
    Continue,
    /// The caller has cancelled this generation.
    Cancelled,
    /// An original admitted input or generation owner is no longer current.
    Invalidated,
}

/// A borrowed, bounded, non-reentrant and non-throwing control observation.
///
/// Implementations read already-owned flags. They must not perform I/O, discover
/// dependencies, invoke arbitrary callbacks or generate source. If invalidation
/// and cancellation are both observable, the adapter returns `Invalidated`.
pub trait RenderControlProbeV1 {
    /// Read the already-bound generation and cancellation state.
    fn poll(&self) -> RenderControlStateV1;
}

/// Caller-selected control for a source rendering call.
#[derive(Clone, Copy)]
pub struct SourceRenderControlV1<'a> {
    /// Borrowed only during the call, never retained in generated metadata.
    pub probe: &'a dyn RenderControlProbeV1,
    /// Inclusive maximum number of elementary work units between polls: 1..256.
    pub max_work_between_polls: u32,
}

/// Source rendering preserves structural rejection and distinct control channels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceTypeRenderErrorV1 {
    /// The unchanged structural failure.
    Rejected(RenderRejected),
    /// The first terminal observation was cancellation.
    Cancelled,
    /// The first terminal observation was invalidation.
    Invalidated,
}

impl std::fmt::Display for SourceTypeRenderErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rejected(error) => std::fmt::Display::fmt(error, f),
            Self::Cancelled => f.write_str("source rendering cancelled"),
            Self::Invalidated => f.write_str("source rendering invalidated"),
        }
    }
}
impl std::error::Error for SourceTypeRenderErrorV1 {}

pub(super) fn failure(code: RenderRejectCode, issue: ValidationIssue) -> RenderRejected {
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: "render.control".into(),
            severity: Severity::Error,
            message: "Source rendering control or output limit rejected".into(),
            origin: None,
            related: vec![],
        }],
    }
}
