//! Source-neutral controlled kernels; these never fabricate a checked program.
use super::super::super::{kernel::Kernel, *};
use super::admit::{Continue, encode_with_work};
use crate::semantic::{
    graph::*, range_protocol::*, render_control::*, request::*, symbol::*, target_types::*,
    validate::*,
};
use TargetResourceReadErrorV1 as E;
/// Borrowed source assembly inputs from one live target-ready caller.
pub struct SourceTargetRenderOptionsV1<'a> {
    /// Shared concrete package/helper/layout options.
    pub structural: &'a TargetRenderOptionsV1,
    /// Exact same live request binding.
    pub binding: &'a TargetRequestBindingV1,
    /// Complete admitted public declaration and support metadata.
    pub resource_inputs: &'a TargetResourceInputsV1,
    /// Independently approved non-value support, retained through this original call.
    pub internal_hasher: Option<&'a InternalHasherSupportInputsV1<'a>>,
    /// Call-bounded control, never retained by the output owner.
    pub control: SourceRenderControlV1<'a>,
}
/// Privately assembled output; structural metadata does not confer source checking.
pub struct SourceTargetTypesV1 {
    pub(in crate::semantic::target_resource) types: Option<TargetTypesV1>,
    pub(in crate::semantic::target_resource) binding: TargetRequestBindingV1,
    pub(in crate::semantic::target_resource) cleanup: super::super::super::wire::Cleanup,
    pub(in crate::semantic::target_resource) terminal:
        std::cell::Cell<Option<RenderControlStateV1>>,
}
impl SourceTargetTypesV1 {
    /// Poll the current caller guard before exposing any returned symbols or bytes.
    pub fn read(
        &self,
        control: &SourceRenderControlV1<'_>,
    ) -> Result<&TargetTypesV1, SourceTypeRenderErrorV1> {
        read_poll(&self.terminal, control)?;
        Ok(self.types.as_ref().expect("live source output owner"))
    }
    /// Borrow the exact attempted binding as metadata, never a live capability.
    pub fn binding(&self) -> &TargetRequestBindingV1 {
        &self.binding
    }
}
impl Drop for SourceTargetTypesV1 {
    fn drop(&mut self) {
        use super::super::super::wire::Wire;
        if let Some(types) = self.types.take() {
            types.api.discard(&mut self.cleanup);
            drop(types.rendered);
        }
    }
}
pub(in crate::semantic::target_resource) fn mapped(error: E) -> RenderRejected {
    mapped_at(error, "resource")
}
/// Stage labels are static source literals; reasons are the closed unit error enum.
/// No request content, identity or raw source is included in this diagnostic.
pub(in crate::semantic::target_resource) fn mapped_at(
    error: E,
    stage: &'static str,
) -> RenderRejected {
    let (code, issue) = match error {
        E::Limit => (RenderRejectCode::Limit, ValidationIssue::Steps),
        E::GraphInvalid | E::MissingReference | E::DuplicateKey => {
            (RenderRejectCode::GraphInvalid, ValidationIssue::Kind)
        }
        _ => (
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Identity,
        ),
    };
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: "render.resource".into(),
            severity: Severity::Error,
            message: format!(
                "Request-bound target resource rejected (stage={stage}, reason={error:?})"
            ),
            origin: None,
            related: vec![],
        }],
    }
}
/// Assemble the complete resource under the same real bounded kernels as the fresh reader.
/// The result is structural metadata; callers retain their live compiler guard separately.
pub fn target_type_resource_controlled_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    control: &SourceRenderControlV1<'_>,
) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, control, None)?;
    target_type_resource_with_work_v1(request, types, projection, &mut owner)
}
/// Encode structural resource metadata under the target call's existing work owner.
pub fn target_type_resource_with_work_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    let work = &mut owner.work;
    match encode_with_work(request, types, projection, work) {
        Ok(artifact) => {
            work.poll()?;
            Ok(artifact)
        }
        Err(error) => work.reject(mapped_at(error, "resource.encode-validate")),
    }
}
/// Opaque accepted Range plan; no public constructor, mutable access or deserializer.
pub struct ValidatedRangeRequestV1<'a> {
    request: &'a TypeEmissionRequest,
    context: &'a RangeValidationContextV1<'a>,
    codecs: Vec<CodecProjectionV1>,
    pub(in crate::semantic::target_resource) spent: u64,
}
impl<'a> ValidatedRangeRequestV1<'a> {
    pub(in crate::semantic::target_resource) fn inputs(
        &'a self,
    ) -> super::super::super::RangeRenderInputsV1<'a> {
        super::super::super::RangeRenderInputsV1 {
            request: self.request,
            validation: self.context.validation,
            bindings: self.context.approved_bindings,
            codecs: &self.codecs,
        }
    }
    /// The exact original borrowed request.
    pub fn request(&self) -> &TypeEmissionRequest {
        self.request
    }
    /// Borrow exact authenticated selections from their original owner.
    pub fn bindings(&self) -> &[RangeProtocolBindingV1] {
        self.context.approved_bindings
    }
    /// Exact per-root source/schema/Range projection maps.
    pub fn codec_projections(&self) -> &[CodecProjectionV1] {
        &self.codecs
    }
}
/// Controlled Range owner binds the accepted structural plan to one exact attempt.
pub struct SourceValidatedRangeRequestV1<'a> {
    pub(in crate::semantic::target_resource) structural: ValidatedRangeRequestV1<'a>,
    binding: &'a TargetRequestBindingV1,
    terminal: std::cell::Cell<Option<RenderControlStateV1>>,
}
impl SourceValidatedRangeRequestV1<'_> {
    pub(in crate::semantic::target_resource) fn retained_terminal(
        &self,
    ) -> Option<RenderControlStateV1> {
        self.terminal.get()
    }
    pub(in crate::semantic::target_resource) fn read_with_work(
        &self,
        work: &mut RenderWorkV1<'_>,
    ) -> Result<&ValidatedRangeRequestV1<'_>, SourceTypeRenderErrorV1> {
        if let Some(state) = self.terminal.get() {
            work.observe(state)?;
        }
        match work.poll() {
            Err(SourceTypeRenderErrorV1::Cancelled) => {
                self.terminal.set(Some(RenderControlStateV1::Cancelled));
                Err(SourceTypeRenderErrorV1::Cancelled)
            }
            Err(SourceTypeRenderErrorV1::Invalidated) => {
                self.terminal.set(Some(RenderControlStateV1::Invalidated));
                Err(SourceTypeRenderErrorV1::Invalidated)
            }
            Err(error) => Err(error),
            Ok(()) => Ok(&self.structural),
        }
    }
    /// Borrow the exact binding; this is not a serialized source proof.
    pub fn binding(&self) -> &TargetRequestBindingV1 {
        self.binding
    }
    /// Recheck control before borrowing the validated Range plan.
    pub fn read(
        &self,
        control: &SourceRenderControlV1<'_>,
    ) -> Result<&ValidatedRangeRequestV1<'_>, SourceTypeRenderErrorV1> {
        read_poll(&self.terminal, control)?;
        Ok(&self.structural)
    }
}
fn range_kernel<'a>(
    request: &'a TypeEmissionRequest,
    context: &'a RangeValidationContextV1<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<ValidatedRangeRequestV1<'a>, E> {
    super::super::super::graph::provenance::provenance::range_request_bounds(request, k)?;
    super::super::super::graph::provenance::provenance::request(request, k)?;
    if !k.equal(&request.graph.semantics, &context.validation.semantics)? {
        return Err(E::RequestMismatch);
    }
    if context.integer_declarations.len() != 8 {
        return Err(E::RangeMismatch);
    }
    let mut kinds = std::collections::BTreeSet::new();
    for integer in context.integer_declarations {
        k.unit()?;
        if !super::super::super::graph::fixed_integer(integer.kind) || !kinds.insert(integer.kind) {
            return Err(E::RangeMismatch);
        }
    }
    for node in &request.graph.nodes {
        if let TypeShape::LibraryOpaque {
            identity,
            role,
            arguments,
            representation_contract,
        } = &node.shape
        {
            let admitted = k
                .find(
                    &context.validation.opaque_declarations,
                    &identity.declaration,
                    |declaration| &declaration.declaration,
                )?
                .ok_or(E::RequestMismatch)?;
            if admitted.role != *role
                || admitted.type_arity != identity.type_arguments.len()
                || admitted.const_arity != identity.const_arguments.len()
                || !k.equal(arguments, &identity.type_arguments)?
                || !k.equal(representation_contract, &admitted.representation_contract)?
            {
                return Err(E::RequestMismatch);
            }
        }
    }
    let mut origins = std::collections::BTreeSet::new();
    for origin in &request.origins.entries {
        k.unit()?;
        if !origins.insert(origin.id) {
            return Err(E::DuplicateKey);
        }
    }
    super::super::super::graph::validate(&request.graph.nodes, &origins, k)?;
    super::super::super::graph::ranges::bindings(request, context.approved_bindings, k)?;
    super::super::super::codec::helpers::range_requirements(request, context.approved_bindings, k)?;
    super::super::super::codec::codecs::eligibility(request, context.approved_bindings, k)?;
    for binding in context.approved_bindings {
        if !k.equal(&binding.identity.declaration, context.range_declaration)? {
            return Err(E::RangeMismatch);
        }
        let integer = k
            .find(&request.graph.nodes, &binding.integer, |node| &node.id)?
            .ok_or(E::RangeMismatch)?;
        let TypeShape::Scalar(kind) = integer.shape else {
            return Err(E::RangeMismatch);
        };
        let selected = k
            .find(context.integer_declarations, &kind, |integer| &integer.kind)?
            .ok_or(E::RangeMismatch)?;
        for signature in [&binding.to_wire_signature, &binding.from_wire_signature] {
            if let DeclType::Named { symbol, args } = &signature.parameters[0].ty {
                let expected = if std::ptr::eq(signature, &binding.to_wire_signature) {
                    &binding.identity.declaration
                } else {
                    &k.find(&request.graph.nodes, &binding.wire, |node| &node.id)?
                        .and_then(|node| node.shape.identity())
                        .ok_or(E::RangeMismatch)?
                        .declaration
                };
                if !k.equal(symbol, expected)? {
                    return Err(E::RangeMismatch);
                }
                if std::ptr::eq(signature, &binding.to_wire_signature) {
                    if args.len() != 1 {
                        return Err(E::RangeMismatch);
                    }
                    let DeclArgument::Type(DeclType::Named { symbol, args }) = &args[0] else {
                        return Err(E::RangeMismatch);
                    };
                    if !args.is_empty() || !k.equal(symbol, &selected.declaration)? {
                        return Err(E::RangeMismatch);
                    }
                } else if !args.is_empty() {
                    return Err(E::RangeMismatch);
                }
            } else {
                return Err(E::RangeMismatch);
            }
        }
    }
    let mut codecs = Vec::new();
    codecs
        .try_reserve_exact(request.codecs.len())
        .map_err(|_| E::Limit)?;
    for index in 0..request.codecs.len() {
        k.unit()?;
        codecs.push(super::super::super::codec::codecs::plan(
            request,
            context.approved_bindings,
            index,
            k,
        )?);
    }
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(ValidatedRangeRequestV1 {
        request,
        context,
        codecs,
        spent: k.work.performed(),
    })
}
/// Validate the accepted additive Range path under its ordinary structural policy.
pub fn validate_range_request_v1<'a>(
    request: &'a TypeEmissionRequest,
    context: &'a RangeValidationContextV1<'a>,
) -> Result<ValidatedRangeRequestV1<'a>, RenderRejected> {
    let probe = Continue;
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
        request.limits.steps,
    )
    .map_err(|error| match error {
        SourceTypeRenderErrorV1::Rejected(error) => error,
        _ => mapped(E::Limit),
    })?;
    let mut k = Kernel {
        work: &mut work,
        bytes: request.limits.steps,
    };
    range_kernel(request, context, &mut k).map_err(mapped)
}
/// Run that same Range admission kernel with distinct, latched source control errors.
pub fn validate_range_source_request_v1<'a>(
    request: &'a TypeEmissionRequest,
    context: &'a RangeValidationContextV1<'a>,
    binding: &'a TargetRequestBindingV1,
    control: &SourceRenderControlV1<'_>,
) -> Result<SourceValidatedRangeRequestV1<'a>, SourceTypeRenderErrorV1> {
    let mut work = RenderWorkV1::new(*control, request.limits.steps)?;
    let result = {
        let mut k = Kernel {
            work: &mut work,
            bytes: request.limits.steps,
        };
        match k.equal(&binding.semantics, &request.graph.semantics) {
            Ok(true) => range_kernel(request, context, &mut k),
            Ok(false) => Err(E::RequestMismatch),
            Err(error) => Err(error),
        }
    };
    match result {
        Ok(structural) => {
            work.poll()?;
            Ok(SourceValidatedRangeRequestV1 {
                structural,
                binding,
                terminal: std::cell::Cell::new(None),
            })
        }
        Err(error) => work.reject(mapped(error)),
    }
}
fn read_poll(
    terminal: &std::cell::Cell<Option<RenderControlStateV1>>,
    control: &SourceRenderControlV1<'_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match terminal.get() {
        Some(RenderControlStateV1::Cancelled) => return Err(SourceTypeRenderErrorV1::Cancelled),
        Some(RenderControlStateV1::Invalidated) => {
            return Err(SourceTypeRenderErrorV1::Invalidated);
        }
        _ => {}
    }
    let result = RenderWorkV1::new(*control, 1).and_then(|mut work| work.poll());
    match result {
        Err(SourceTypeRenderErrorV1::Cancelled) => {
            terminal.set(Some(RenderControlStateV1::Cancelled));
            Err(SourceTypeRenderErrorV1::Cancelled)
        }
        Err(SourceTypeRenderErrorV1::Invalidated) => {
            terminal.set(Some(RenderControlStateV1::Invalidated));
            Err(SourceTypeRenderErrorV1::Invalidated)
        }
        other => other,
    }
}
