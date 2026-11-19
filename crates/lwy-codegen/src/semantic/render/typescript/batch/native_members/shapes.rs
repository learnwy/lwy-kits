//! Borrow the admitted graph/library shape without inventing a graph identity.
use super::super::super::signature_plan::ReferencePlan as R;
use super::model::*;
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        DefinitionBodyV1, DefinitionIdV1, ResourceTypeShapeV1, SourceTargetWorkV1,
        TargetResourceReadErrorV1 as E,
    },
};

pub(in crate::semantic::render::typescript) enum Shape<'a> {
    Graph(&'a TypeShape),
    Library(&'a ResourceTypeShapeV1),
}
pub(in crate::semantic::render::typescript) fn rejected(
    error: E,
) -> crate::semantic::validate::RenderRejected {
    use crate::semantic::validate::*;
    RenderRejected {
        code: if error == E::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn definition<'a>(
    id: DefinitionIdV1,
    inputs: NativeMemberInputs<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<R<'a>, SourceTypeRenderErrorV1> {
    match &inputs.view.definition_by_id_with_work(id, owner)?.body {
        DefinitionBodyV1::InternalHasherBorrow { .. } => owner.reject(rejected(E::GraphInvalid)),
        DefinitionBodyV1::RequestNode { type_id } => Ok(R::Graph(*type_id)),
        DefinitionBodyV1::LibraryInstance { reference, .. } => Ok(R::Supplied(reference)),
    }
}
pub(in crate::semantic::render::typescript) fn shape<'a>(
    reference: R<'a>,
    inputs: NativeMemberInputs<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Shape<'a>, SourceTypeRenderErrorV1> {
    let id = match reference {
        R::Graph(id) => Some(id),
        R::Supplied(reference) => match &inputs.view.definition_with_work(reference, owner)?.body {
            DefinitionBodyV1::InternalHasherBorrow { .. } => {
                return owner.reject(rejected(E::GraphInvalid));
            }
            DefinitionBodyV1::RequestNode { type_id } => Some(*type_id),
            DefinitionBodyV1::LibraryInstance { shape, .. } => return Ok(Shape::Library(shape)),
        },
    };
    for node in &inputs.request.graph.nodes {
        owner.unit()?;
        if Some(node.id) == id {
            return Ok(Shape::Graph(&node.shape));
        }
    }
    owner.reject(rejected(E::MissingReference))
}
pub(in crate::semantic::render::typescript) fn scalar(
    reference: R<'_>,
    kind: ScalarKind,
    inputs: NativeMemberInputs<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    Ok(match shape(reference, inputs, owner)? {
        Shape::Graph(TypeShape::Scalar(actual))
        | Shape::Library(ResourceTypeShapeV1::Scalar(actual)) => *actual == kind,
        _ => false,
    })
}
pub(in crate::semantic::render::typescript) fn cases<'a>(
    reference: R<'a>,
    inputs: NativeMemberInputs<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<&'a [EnumCase], SourceTypeRenderErrorV1> {
    match shape(reference, inputs, owner)? {
        Shape::Graph(TypeShape::Enum { cases, .. })
        | Shape::Library(ResourceTypeShapeV1::Enum { cases, .. }) => Ok(cases),
        _ => owner.reject(rejected(E::ProjectionMismatch)),
    }
}
pub(in crate::semantic::render::typescript) fn named_cases(
    reference: R<'_>,
    names: &[&str],
    inputs: NativeMemberInputs<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let cases = cases(reference, inputs, owner)?;
    if cases.len() != names.len() {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    for (case, name) in cases.iter().zip(names) {
        if !owner
            .compare_bytes(case.name.as_bytes(), name.as_bytes())?
            .is_eq()
            || case.constructor_visibility != Visibility::Public
        {
            return owner.reject(rejected(E::ProjectionMismatch));
        }
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn result<'a>(
    reference: R<'a>,
    inputs: NativeMemberInputs<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(R<'a>, R<'a>), SourceTypeRenderErrorV1> {
    match shape(reference, inputs, owner)? {
        Shape::Graph(TypeShape::Result { ok, error }) => Ok((R::Graph(*ok), R::Graph(*error))),
        Shape::Library(ResourceTypeShapeV1::Result { ok, error }) => Ok((
            definition(*ok, inputs, owner)?,
            definition(*error, inputs, owner)?,
        )),
        _ => owner.reject(rejected(E::ProjectionMismatch)),
    }
}
pub(in crate::semantic::render::typescript) fn limits(
    reference: R<'_>,
    inputs: NativeMemberInputs<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let expected = [
        ("max_depth", ScalarKind::UInt32),
        ("max_bytes", ScalarKind::UInt64),
    ];
    match shape(reference, inputs, owner)? {
        Shape::Graph(TypeShape::Record { fields, .. }) => {
            if fields.len() != expected.len() {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            for (field, (name, kind)) in fields.iter().zip(expected) {
                if field.optional
                    || field.visibility != Visibility::Public
                    || !owner
                        .compare_bytes(field.name.as_bytes(), name.as_bytes())?
                        .is_eq()
                    || !scalar(R::Graph(field.ty), kind, inputs, owner)?
                {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
            }
        }
        Shape::Library(ResourceTypeShapeV1::Record { fields, .. }) => {
            if fields.len() != expected.len() {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            for (field, (name, kind)) in fields.iter().zip(expected) {
                let child = definition(field.ty, inputs, owner)?;
                if field.optional
                    || field.visibility != Visibility::Public
                    || !owner
                        .compare_bytes(field.name.as_bytes(), name.as_bytes())?
                        .is_eq()
                    || !scalar(child, kind, inputs, owner)?
                {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
            }
        }
        _ => return owner.reject(rejected(E::ProjectionMismatch)),
    }
    Ok(())
}
