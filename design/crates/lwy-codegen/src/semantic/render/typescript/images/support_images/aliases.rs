//! Graph and library paths share an owner only for the same checked concrete image.
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, SupportTypeDefinitionV1, SupportTypeShapeV1 as S},
    target_types::TargetTypeRefV1,
};
pub(in crate::semantic::render::typescript) fn graph_alias(
    definition: &SupportTypeDefinitionV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<TypeId>, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            for node in &request.graph.nodes {
                k.unit()?;
                let same = match (&definition.shape, &node.shape) {
                    (S::Scalar(a), TypeShape::Scalar(b)) => a == b,
                    (
                        S::Record { identity, .. },
                        TypeShape::Record {
                            identity: actual, ..
                        },
                    )
                    | (
                        S::Enum { identity, .. },
                        TypeShape::Enum {
                            identity: actual, ..
                        },
                    ) => {
                        if !k.equal(&identity.declaration, &actual.declaration)?
                            || !k.equal(&identity.const_arguments, &actual.const_arguments)?
                            || identity.type_arguments.len() != actual.type_arguments.len()
                        {
                            false
                        } else {
                            let mut same = true;
                            for (reference, id) in
                                identity.type_arguments.iter().zip(&actual.type_arguments)
                            {
                                same &= k.equal(reference, &TargetTypeRefV1::Graph(*id))?;
                            }
                            same
                        }
                    }
                    _ => false,
                };
                if same {
                    return Ok(Some(node.id));
                }
            }
            Ok(None)
        },
        super::super::super::native_members::rejected,
    )
}
