//! Trusted composition inputs are separate from the untrusted graph request.
use super::{
    Budget, RenderRejectCode, RenderRejected, ValidatedRequest, ValidationIssue, reject, values::*,
};
use crate::semantic::{graph::*, request::TypeEmissionRequest};
use std::collections::BTreeMap;
/// Explicit admission of a selected library-owned opaque representation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpaqueDeclaration {
    /// Exact trusted source declaration identity.
    pub declaration: RenderSymbolId,
    /// Selected closed role.
    pub role: OpaqueRole,
    /// Declared type arity.
    pub type_arity: usize,
    /// Declared const arity.
    pub const_arity: usize,
    /// Exact public representation contract.
    pub representation_contract: Revision,
}
/// Trusted contract selection injected by the compiler composition, never read from process state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderValidationContext {
    /// Exact accepted semantics revision.
    pub semantics: Revision,
    /// Selected trusted library declarations; an arbitrary package cannot self-admit.
    pub opaque_declarations: Vec<OpaqueDeclaration>,
}
/// Validate against an explicitly selected semantics revision and trusted opaque declarations.
/// The caller owns trust admission; this function does not infer trust from a package name.
pub fn validate_request_with_context<'a>(
    request: &'a TypeEmissionRequest,
    context: &RenderValidationContext,
) -> Result<ValidatedRequest<'a>, RenderRejected> {
    super::validate_with_context(request, Some(context))
}
pub(super) fn validate(
    request: &TypeEmissionRequest,
    context: Option<&RenderValidationContext>,
    budget: &mut Budget,
) -> Result<(), RenderRejected> {
    let mut admitted = BTreeMap::new();
    if let Some(c) = context {
        require(revision(&c.semantics), ValidationIssue::Identity)?;
        if c.semantics != request.graph.semantics {
            return Err(reject(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Identity,
                None,
            ));
        }
        budget.charge(c.opaque_declarations.len())?;
        for d in &c.opaque_declarations {
            require(
                symbol(&d.declaration)
                    && revision(&d.representation_contract)
                    && admitted.insert(&d.declaration, d).is_none(),
                ValidationIssue::Identity,
            )?;
        }
    }
    for n in &request.graph.nodes {
        budget.charge(1)?;
        if let TypeShape::LibraryOpaque {
            identity,
            role,
            arguments,
            representation_contract,
        } = &n.shape
        {
            budget.charge(identity.argument_order.len())?;
            let Some(d) = admitted.get(&identity.declaration) else {
                return Err(reject(
                    RenderRejectCode::ContractMismatch,
                    ValidationIssue::Kind,
                    Some(n.origin),
                ));
            };
            require(
                d.role == *role
                    && !identity
                        .argument_order
                        .iter()
                        .any(|slot| matches!(slot, NominalArgumentV1::Codec(_)))
                    && d.type_arity == identity.type_arguments.len()
                    && d.const_arity == identity.const_arguments.len()
                    && arguments == &identity.type_arguments
                    && d.representation_contract == *representation_contract,
                ValidationIssue::Kind,
            )?;
        }
    }
    Ok(())
}
