use super::super::super::{actual_signature::ActualSignature, signature_plan::ReferencePlan};
use crate::semantic::{
    graph::TypeId,
    request::TypeEmissionRequest,
    target_binding_plan::{BindingBuiltinInputV1, BindingScalarInputV1, BindingTypeInputV1},
    target_resource::{PreparedTargetTypeViewV1, SupportTypeDefinitionV1},
    target_types::{TargetHelperBindingV1, TargetRenderOptionsV1},
};

/// Original selections are separate from candidate definitions and their ports.
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) struct NativeMemberInputs<'a> {
    pub request: &'a TypeEmissionRequest,
    pub view: &'a PreparedTargetTypeViewV1,
    pub options: &'a TargetRenderOptionsV1,
    pub support: &'a [SupportTypeDefinitionV1],
    pub types: &'a [BindingTypeInputV1<'a>],
    pub scalars: &'a [BindingScalarInputV1<'a>],
    pub builtins: &'a [BindingBuiltinInputV1<'a>],
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) enum NativeRecipe<'a> {
    Hash {
        hasher: &'a crate::semantic::target_types::TargetTypeRefV1,
        unit: ReferencePlan<'a>,
        issuer: &'a TargetHelperBindingV1,
        registration: &'a TargetHelperBindingV1,
        representation_contract: &'a crate::semantic::graph::Revision,
    },
    Compare {
        order: ReferencePlan<'a>,
    },
    Debug {
        limits: ReferencePlan<'a>,
        text: ReferencePlan<'a>,
        error: ReferencePlan<'a>,
        result: ReferencePlan<'a>,
    },
    OptionalProject {
        child: ReferencePlan<'a>,
        result: ReferencePlan<'a>,
        issuer: &'a TargetHelperBindingV1,
    },
    ResultProject {
        value: ReferencePlan<'a>,
        error: ReferencePlan<'a>,
        result: ReferencePlan<'a>,
        issuer: &'a TargetHelperBindingV1,
    },
    Tag {
        ordinal: ReferencePlan<'a>,
    },
}

pub(in crate::semantic::render::typescript) struct NativeMemberPlan<'a> {
    pub receiver: TypeId,
    pub helper: &'a TargetHelperBindingV1,
    pub recipe: NativeRecipe<'a>,
    pub signature: ActualSignature,
    pub representations: Vec<&'a TargetHelperBindingV1>,
}

impl NativeMemberPlan<'_> {
    pub(in crate::semantic::render::typescript) fn role(
        &self,
    ) -> crate::semantic::target_types::ValueOperationRoleV1 {
        use crate::semantic::target_types::ValueOperationRoleV1 as V;
        match self.recipe {
            NativeRecipe::Hash { .. } => V::HashInternal,
            NativeRecipe::Compare { .. } => V::Compare,
            NativeRecipe::Debug { .. } => V::Debug,
            _ => V::Project,
        }
    }
}
