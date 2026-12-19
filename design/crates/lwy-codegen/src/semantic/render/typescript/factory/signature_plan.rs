//! Borrowed semantic references are materialized only inside an owned cleanup guard.
use crate::semantic::{
    graph::{Ownership, ReturnOwnership, TypeId},
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::TargetTypeRefV1,
};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) enum ReferencePlan<'a> {
    Graph(TypeId),
    Supplied(&'a TargetTypeRefV1),
}
impl ReferencePlan<'_> {
    pub(in crate::semantic::render::typescript) fn key_len(
        &self,
        k: &mut Kernel<'_, '_>,
    ) -> Result<usize, E> {
        match self {
            Self::Graph(id) => Ok(k.key(&TargetTypeRefV1::Graph(*id))?.len()),
            Self::Supplied(reference) => Ok(k.key(*reference)?.len()),
        }
    }
    pub(in crate::semantic::render::typescript) fn materialize(
        &self,
        k: &mut Kernel<'_, '_>,
    ) -> Result<TargetTypeRefV1, E> {
        match self {
            Self::Graph(id) => {
                k.unit()?;
                Ok(TargetTypeRefV1::Graph(*id))
            }
            Self::Supplied(reference) => k.copy(*reference),
        }
    }
}
pub(in crate::semantic::render::typescript) struct ParameterPlan<'a> {
    pub reference: ReferencePlan<'a>,
    pub ownership: Ownership,
}
pub(in crate::semantic::render::typescript) struct SignaturePlan<'a> {
    pub parameters: Vec<ParameterPlan<'a>>,
    pub returns: ReferencePlan<'a>,
    pub return_ownership: ReturnOwnership,
}
