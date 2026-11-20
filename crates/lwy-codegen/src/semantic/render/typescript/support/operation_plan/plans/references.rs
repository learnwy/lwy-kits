//! Required runtime values resolve through the actual admitted definition closure.
use crate::semantic::render::typescript::signature_plan::ReferencePlan;
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{
        DefinitionBodyV1, ProjectedTypeShapeV1 as S, TargetDefinitionClosureV1,
        TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel,
    },
};

pub(in crate::semantic::render::typescript) fn scalar<'a>(
    kind: ScalarKind,
    request: &TypeEmissionRequest,
    closure: &'a TargetDefinitionClosureV1,
    k: &mut Kernel<'_, '_>,
) -> Result<ReferencePlan<'a>, E> {
    for node in &request.graph.nodes {
        k.unit()?;
        if matches!(node.shape, TypeShape::Scalar(actual) if actual == kind)
            || (kind == ScalarKind::Unit
                && matches!(&node.shape, TypeShape::Tuple(children) if children.is_empty()))
        {
            return Ok(ReferencePlan::Graph(node.id));
        }
    }
    for definition in &closure.definitions {
        k.unit()?;
        if let DefinitionBodyV1::LibraryInstance {
            reference, shape, ..
        } = &definition.body
        {
            if matches!(shape, S::Scalar(actual) if *actual == kind)
                || (kind == ScalarKind::Unit
                    && matches!(shape, S::Tuple(children) if children.is_empty()))
            {
                return Ok(ReferencePlan::Supplied(reference));
            }
        }
    }
    Err(E::MissingReference)
}
