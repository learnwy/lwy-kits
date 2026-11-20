//! Exact checked source definitions and public/private implementation relations.
use super::super::*;
use crate::semantic::{graph::*, request::*, target_types::*};
/// Original catalogue-facing or implementation declaration template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingSourceTemplateV1 {
    /// Full original declaration identity.
    pub declaration: RenderSymbolId,
    /// Original symbolic signature.
    pub signature: DeclSignature,
    /// Mixed formal order.
    pub formal_order: Vec<BindingArgumentKindV1>,
    /// Type binder positions in mixed order.
    pub type_arguments: Vec<u32>,
    /// Length binder positions in mixed order.
    pub length_arguments: Vec<u32>,
    /// Profile binder positions in mixed order.
    pub profile_arguments: Vec<u32>,
    /// Actual declaring Self type.
    pub self_type: Option<DeclType>,
    /// Actual declaring owner and member.
    pub member: Option<BindingSourceMemberV1>,
    /// Actual source visibility.
    pub visibility: TargetVisibilityV1,
    /// Original guarded source definition.
    pub definition: BindingSourceDefinitionV1,
}
/// Original declaration and optional parsed body, never a target symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingSourceDefinitionV1 {
    /// Full original declaration identity.
    pub declaration: RenderSymbolId,
    /// Original declaration range.
    pub declaration_origin: OriginId,
    /// Original parsed body range; absent only for bodyless declarations.
    pub body_origin: Option<OriginId>,
}
/// Actual checked declaration membership, including member occurrence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingSourceMemberV1 {
    /// Real declaring owner.
    pub owner: RenderSymbolId,
    /// Real member declaration.
    pub member: RenderSymbolId,
}
/// One original typed resolved call, with symbolic caller-binder substitutions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingCheckedCallEdgeV1 {
    /// Original caller definition and body.
    pub caller: BindingSourceDefinitionV1,
    /// Actual resolved callee.
    pub callee: RenderSymbolId,
    /// Original complete call range.
    pub call_origin: OriginId,
    /// Actual callee arguments in mixed formal order.
    pub callee_arguments: Vec<DeclArgument>,
    /// Checked signature after the edge substitution.
    pub callee_signature: DeclSignature,
    /// Actual callee member resolution, absent for free calls.
    pub member: Option<BindingSourceMemberV1>,
}
/// A distinct admitted intrinsic reached through genuine finite checked paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingImplementationAssociationV1 {
    /// Original private implementation template.
    pub implementation: BindingSourceTemplateV1,
    /// Original builtin attribute range.
    pub intrinsic_origin: OriginId,
    /// Original intrinsic semantics.
    pub semantics: Revision,
    /// Original intrinsic helper requirements.
    pub requirements: Vec<HelperRequirement>,
    /// Nonempty genuine paths from the public declaration to this implementation.
    pub paths: Vec<Vec<BindingCheckedCallEdgeV1>>,
}
mod validation;
pub(in crate::semantic::target_binding_plan) use validation::{
    minor, validate_index, validate_instance,
};
