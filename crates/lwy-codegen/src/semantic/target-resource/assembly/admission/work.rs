//! One request/control owner for target planning, emission and shared completion.
use super::source::mapped;
use super::super::super::{SourceValidatedRangeRequestV1, TargetResourceReadErrorV1 as E};
use crate::semantic::{graph::Digest, render_control::*, request::TypeEmissionRequest};

use crate::semantic::validate::{RenderDiagnostic, RenderRejected, Severity};

/// A call-local meter bound to the exact borrowed request and control.
///
/// Construct this before target planning or emission. Prior authenticated Range
/// admission is imported once here; every subsequent stage borrows this owner.
/// No raw mutable meter escapes, so replacing a meter cannot reset spent work.
/// Dropping the owner never polls or allocates. It carries no source authority.
pub struct SourceTargetWorkV1<'a, 'p> {
    pub(in crate::semantic::target_resource) request: &'a TypeEmissionRequest,
    pub(in crate::semantic::target_resource) work: RenderWorkV1<'p>,
    pub(in crate::semantic::target_resource) range: Option<&'a SourceValidatedRangeRequestV1<'a>>,
    control: &'p SourceRenderControlV1<'p>,
    structural_range: Option<&'a super::super::super::ValidatedRangeRequestV1<'a>>,
    identity: Option<WorkIdentity>,
}
impl<'a, 'p> SourceTargetWorkV1<'a, 'p> {
    /// Start with the request's total ceiling and optionally import prior Range work.
    /// A structurally equal replacement request is still a different attempt.
    /// Borrow the exact `options.control` object if this call will assemble output;
    /// a copied control is a different object even when it uses the same probe.
    /// Invalid intervals reject first; a retained Range stop precedes any fresh poll.
    pub fn new(
        request: &'a TypeEmissionRequest,
        control: &'p SourceRenderControlV1<'p>,
        range: Option<&'a SourceValidatedRangeRequestV1<'a>>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        let terminal = range.and_then(|range| range.retained_terminal());
        let mut work = RenderWorkV1::with_terminal(*control, request.limits.steps, terminal)?;
        if let Some(range) = range {
            let validated = range.read_with_work(&mut work)?;
            if !std::ptr::eq(validated.request(), request) {
                return work.reject(mapped(E::RequestMismatch));
            }
            work.inherit_spent(range.structural.spent)?;
        }
        Ok(Self {
            request,
            work,
            range,
            control,
            structural_range: None,
            identity: None,
        })
    }
    /// Import a real structural Range admission once, without source authentication.
    pub fn from_structural_range(
        range: &'a super::super::super::ValidatedRangeRequestV1<'a>,
        control: &'p SourceRenderControlV1<'p>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        let mut owner = Self::new(range.inputs().request, control, None)?;
        owner.work.inherit_spent(range.spent)?;
        owner.structural_range = Some(range);
        owner.poll()?;
        Ok(owner)
    }
    pub(in crate::semantic::target_resource) fn range_attachment(&self) -> RangeAttachment<'a> {
        if let Some(source) = self.range {
            RangeAttachment::Source(source)
        } else if let Some(structural) = self.structural_range {
            RangeAttachment::Structural(structural)
        } else {
            RangeAttachment::None
        }
    }
    /// Borrow original authenticated Range inputs without creating another read meter.
    pub fn range_inputs(
        &mut self,
    ) -> Result<Option<RangeRenderInputsV1<'a>>, SourceTypeRenderErrorV1> {
        self.poll()?;
        let result = if let Some(range) = self.range {
            self.check_source_range(range)?;
            range.read_with_work(&mut self.work)?;
            Some(range.structural.inputs())
        } else {
            self.structural_range.map(|range| range.inputs())
        };
        self.poll()?;
        Ok(result)
    }
    /// Verify the exact source Range attachment before a composed Range stage.
    pub(in crate::semantic) fn check_source_range(
        &mut self,
        range: &SourceValidatedRangeRequestV1<'_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.poll()?;
        self.unit()?;
        if !self
            .range
            .is_some_and(|attached| std::ptr::eq(attached, range))
        {
            return self.reject(mapped(E::RequestMismatch));
        }
        self.poll()
    }
    pub(in crate::semantic) fn bind_identity(
        &mut self,
    ) -> Result<WorkIdentity, SourceTypeRenderErrorV1> {
        self.poll()?;
        self.unit()?;
        if self.identity.is_none() {
            self.admit_items(1)?;
            self.identity = Some(WorkIdentity(std::rc::Rc::new(())));
        }
        self.unit()?;
        let identity = WorkIdentity(std::rc::Rc::clone(
            &self.identity.as_ref().expect("initialized identity").0,
        ));
        self.poll()?;
        Ok(identity)
    }
    pub(in crate::semantic) fn check_identity(
        &mut self,
        identity: &WorkIdentity,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.poll()?;
        self.unit()?;
        if !self
            .identity
            .as_ref()
            .is_some_and(|own| std::rc::Rc::ptr_eq(&own.0, &identity.0))
        {
            return self.reject(mapped(E::RequestMismatch));
        }
        self.poll()
    }
    /// Borrow the exact original request; it stays immutable throughout the call.
    pub fn request(&self) -> &'a TypeEmissionRequest {
        self.request
    }
    /// Admit one elementary target visit, comparison or emitted byte.
    pub fn unit(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        self.work.unit()
    }
    /// Poll at a target stage boundary or immediately before publication.
    pub fn poll(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        self.work.poll()
    }
    /// Return a pending target rejection after observing the same latched control.
    pub fn reject<T>(
        &mut self,
        error: crate::semantic::validate::RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        self.work.reject(error)
    }
    /// Total actual work, including the single imported Range admission.
    pub fn performed(&self) -> u64 {
        self.work.performed()
    }
    /// Lower the total ceiling; larger values cannot restore previously spent work.
    pub fn tighten_steps(&mut self, steps: u64) -> Result<(), SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        self.work.tighten_steps(steps)
    }
    /// Admit storage for a future bounded target pass without debiting its visits.
    pub fn admit_items(&mut self, items: u64) -> Result<(), SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        self.work.admit_items(items)
    }
    /// Compare target metadata with per-byte admission and bounded polling.
    pub fn compare_bytes(
        &mut self,
        left: &[u8],
        right: &[u8],
    ) -> Result<std::cmp::Ordering, SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        self.work.compare_bytes(left, right)
    }
    /// Reserve a target byte buffer under this request's artifact limit.
    pub fn buffer(
        &mut self,
        planned_bytes: u64,
    ) -> Result<RenderBufferV1, SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        RenderBufferV1::new(
            planned_bytes,
            self.request.limits.artifact_bytes,
            &mut self.work,
        )
    }
    /// Append target bytes under the same meter used by planning and completion.
    pub fn append(
        &mut self,
        buffer: &mut RenderBufferV1,
        bytes: &[u8],
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.poll()?;
        buffer.append(bytes, self.request.limits.artifact_bytes, &mut self.work)
    }
    /// Finish provisional target bytes after polling the original control.
    pub fn finish(&mut self, buffer: RenderBufferV1) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        self.poll()?;
        buffer.finish(&mut self.work)
    }
    /// Hash actual target bytes with per-byte admission under the shared owner.
    pub fn digest(&mut self, bytes: &[u8]) -> Result<Digest, SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        render_digest_v1(bytes, &mut self.work)
    }
    pub(in crate::semantic) fn check(
        &mut self,
        request: &TypeEmissionRequest,
        control: Option<&SourceRenderControlV1<'_>>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.sync_terminal()?;
        self.work.poll()?;
        if !std::ptr::eq(self.request, request)
            || control.is_some_and(|control| !std::ptr::eq(self.control, control))
        {
            return self.work.reject(mapped(E::RequestMismatch));
        }
        if let Some(range) = self.range {
            range.read_with_work(&mut self.work)?;
        }
        self.work.tighten_steps(request.limits.steps)
    }
    /// Lend the existing meter only inside a semantic-internal bounded stage.
    pub(in crate::semantic) fn with_wire<T, E>(
        &mut self,
        request: &TypeEmissionRequest,
        run: impl FnOnce(&mut super::super::super::kernel::Kernel<'_, '_>) -> Result<T, E>,
        rejected: impl FnOnce(E) -> crate::semantic::validate::RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        self.check(request, None)?;
        let result = run(&mut super::super::super::kernel::Kernel {
            work: &mut self.work,
            bytes: request.limits.artifact_bytes,
        });
        match result {
            Ok(value) => {
                self.work.poll()?;
                Ok(value)
            }
            Err(error) => self.work.reject(rejected(error)),
        }
    }
    fn sync_terminal(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
        let terminal = self
            .work
            .retained_terminal()
            .or_else(|| self.range.and_then(|range| range.retained_terminal()));
        if let Some(state) = terminal {
            self.work.observe(state)?;
        }
        Ok(())
    }
}

pub(in crate::semantic::target_resource) enum RangeAttachment<'a> {
    None,
    Source(&'a SourceValidatedRangeRequestV1<'a>),
    Structural(&'a super::super::super::ValidatedRangeRequestV1<'a>),
}
impl RangeAttachment<'_> {
    pub(in crate::semantic::target_resource) fn same(&self, other: &RangeAttachment<'_>) -> bool {
        match (self, other) {
            (Self::None, RangeAttachment::None) => true,
            (Self::Source(a), RangeAttachment::Source(b)) => std::ptr::eq(*a, *b),
            (Self::Structural(a), RangeAttachment::Structural(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

// Only a work owner can allocate this identity. No request address or caller ID is stored.
pub(in crate::semantic) struct WorkIdentity(std::rc::Rc<()>);
/// Original borrowed Range inputs; structural admission conveys no source proof.
pub struct RangeRenderInputsV1<'a> {
    /// Exact admitted request.
    pub request: &'a TypeEmissionRequest,
    /// Original trusted validation context.
    pub validation: &'a crate::semantic::validate::RenderValidationContext,
    /// Exact approved protocol selections.
    pub bindings: &'a [crate::semantic::range_protocol::RangeProtocolBindingV1],
    /// Original admitted codec projections.
    pub codecs: &'a [super::super::super::CodecProjectionV1],
}

/// Carry one closed numeric limit observation through the existing rejection envelope.
pub(in crate::semantic::target_resource) fn with_resource_limits<T>(
    k: &mut super::super::super::kernel::Kernel<'_, '_>,
    run: impl FnOnce(&mut super::super::super::kernel::Kernel<'_, '_>) -> Result<T, E>,
) -> Result<T, RenderRejected> {
    k.work.begin_resource_limits("assembly_join");
    let result = run(k);
    let (stage, bound) = k.work.take_resource_limit();
    result.map_err(|error| {
        let (stage, stage_start) = stage.unwrap_or(("assembly_join", k.work.performed()));
        let mut rejected = super::source::mapped_at(error, stage);
        if error == E::Limit {
            let performed = k.work.performed();
            let stage_work = performed - stage_start;
            let (code, message) = if let Some((dimension, required, available)) = bound {
                // Fixed wire shape for consumers; the numeric tuple carries no source data.
                (
                    format!("render.resource.bound.{dimension}"),
                    format!("{stage},{performed},{stage_work},{required},{available}"),
                )
            } else {
                (
                    "render.resource.bound.unclassified".into(),
                    format!("{stage},{performed},{stage_work}"),
                )
            };
            rejected.diagnostics.push(RenderDiagnostic {
                code,
                severity: Severity::Error,
                message,
                origin: None,
                related: vec![],
            });
        }
        rejected
    })
}
