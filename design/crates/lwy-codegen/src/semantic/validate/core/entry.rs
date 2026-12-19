//! Bounded structural validation and opaque validated request access.
use super::{context, exports, helpers, origins, values, *};
use crate::semantic::validate::graph;
use crate::semantic::{
    codec_plan::CodecPlan,
    graph::{TypeId, TypeNode, TypeShape},
    request::*,
};
use std::collections::BTreeMap;
/// Successfully validated structural input. This is not a source-checking or rendering capability.
#[derive(Debug)]
pub struct ValidatedRequest<'a> {
    request: &'a TypeEmissionRequest,
    nodes: BTreeMap<TypeId, &'a TypeNode>,
    codecs: Vec<CodecPlan>,
    helpers: Vec<HelperRequirement>,
}
impl<'a> ValidatedRequest<'a> {
    /// The immutable original request.
    pub fn request(&self) -> &'a TypeEmissionRequest {
        self.request
    }
    /// Resolve a graph-local type ID in this request only.
    pub fn node(&self, id: TypeId) -> Option<&'a TypeNode> {
        self.nodes.get(&id).copied()
    }
    /// Validated per-root codec traversals, including private conversions and presence modes.
    pub fn codec_plans(&self) -> &[CodecPlan] {
        &self.codecs
    }
    /// Exact merged transitive helper requirements in contract-ID order.
    pub fn helper_requirements(&self) -> &[HelperRequirement] {
        &self.helpers
    }
}
pub(crate) struct Budget {
    remaining: u64,
}
impl Budget {
    pub(crate) fn new(steps: u64) -> Self {
        Self { remaining: steps }
    }
}
impl Budget {
    pub(crate) fn references(&mut self, shape: &TypeShape) -> Result<Vec<TypeId>, RenderRejected> {
        self.admit_references(shape)?;
        Ok(shape.references())
    }
    pub(crate) fn payload_references(
        &mut self,
        shape: &TypeShape,
    ) -> Result<Vec<TypeId>, RenderRejected> {
        self.admit_payload_references(shape)?;
        Ok(shape.payload_references())
    }
    fn admit_references(&mut self, shape: &TypeShape) -> Result<(), RenderRejected> {
        self.charge(shape.reference_groups_len())?;
        let count = shape
            .reference_count()
            .ok_or_else(|| reject(RenderRejectCode::Limit, ValidationIssue::Steps, None))?;
        self.charge(count)
    }
    pub(crate) fn admit_payload_references(
        &mut self,
        shape: &TypeShape,
    ) -> Result<(), RenderRejected> {
        self.charge(shape.reference_groups_len())?;
        let count = shape
            .payload_reference_count()
            .ok_or_else(|| reject(RenderRejectCode::Limit, ValidationIssue::Steps, None))?;
        self.charge(count)
    }
    pub(crate) fn charge(&mut self, count: usize) -> Result<(), RenderRejected> {
        self.remaining = self
            .remaining
            .checked_sub(count as u64)
            .ok_or_else(|| reject(RenderRejectCode::Limit, ValidationIssue::Steps, None))?;
        Ok(())
    }
}
/// Validate graph/request/codec/helper invariants without invoking a source compiler or emitter.
/// No filesystem, environment, clock, service or source lookup occurs.
pub fn validate_request(
    request: &TypeEmissionRequest,
) -> Result<ValidatedRequest<'_>, RenderRejected> {
    validate_with_context(request, None)
}
pub(crate) fn validate_with_context<'a>(
    request: &'a TypeEmissionRequest,
    context: Option<&RenderValidationContext>,
) -> Result<ValidatedRequest<'a>, RenderRejected> {
    if request.limits.type_nodes == 0
        || request.limits.artifact_files == 0
        || request.limits.artifact_bytes == 0
        || request.limits.steps == 0
        || request.graph.nodes.len() as u64 > request.limits.type_nodes
    {
        return Err(reject(
            RenderRejectCode::Limit,
            ValidationIssue::Limits,
            None,
        ));
    }
    let mut budget = Budget::new(request.limits.steps);
    origins::validate(&request.origins, &mut budget)?;
    let nodes = graph::validate(request, &mut budget)?;
    context::validate(request, context, &mut budget)?;
    exports::validate(request, &nodes, &mut budget)?;
    let helpers = helpers::validate(&request.helper_contracts, &mut budget)?;
    let codecs = crate::semantic::codec_plan::plan(request, &nodes, &mut budget)?;
    Ok(ValidatedRequest {
        request,
        nodes,
        codecs,
        helpers,
    })
}

pub(crate) use values::{ident as valid_ident, path as valid_artifact_path};
pub(crate) fn valid_conversion_symbol(
    s: &crate::semantic::graph::RenderSymbolId,
    module: &crate::semantic::graph::ModuleId,
) -> bool {
    values::symbol(s)
        && s.kind == crate::semantic::graph::DeclarationKind::Function
        && &s.module == module
}

impl ValidatedRequest<'_> {
    /// Check exact helper imports requested by a concrete emitter against admitted declarations.
    /// No missing contract, revision conflict or absent symbol is silently substituted.
    pub fn validate_helper_requirements(
        &self,
        requirements: &[HelperRequirement],
    ) -> Result<(), RenderRejected> {
        let index = self
            .request
            .helper_contracts
            .iter()
            .map(|c| (c.id.as_str(), c))
            .collect();
        let mut seen = std::collections::BTreeSet::new();
        let mut budget = Budget::new(self.request.limits.steps);
        for requirement in requirements {
            budget.charge(1 + requirement.symbols.len())?;
            if !seen.insert(&requirement.contract_id) {
                return Err(invalid(ValidationIssue::Helper));
            }
            helpers::check_requirement(requirement, &index)?;
        }
        Ok(())
    }
}
