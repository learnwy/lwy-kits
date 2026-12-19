//! Product member signatures preserve semantic names, presence and borrowing.
use super::{
    model::*,
    signatures::{presence, rejected},
};
use crate::semantic::render::typescript::{actual_signature, signature_plan::*};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
    },
    target_types::ValueOperationRoleV1 as R,
};

pub(in crate::semantic::render::typescript) fn members<'a>(
    view: &'a PreparedTargetTypeViewV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<PlannedOperation<'a>>, SourceTypeRenderErrorV1> {
    let sources = view.with_checked_metadata(
        owner,
        |request, _, _, k| {
            let mut count = 0usize;
            for node in &request.graph.nodes {
                k.unit()?;
                let added = match &node.shape {
                    TypeShape::Record { fields, .. } => {
                        fields.len().checked_mul(2).ok_or(E::Limit)?
                    }
                    TypeShape::Newtype { .. } => 1,
                    TypeShape::Tuple(children) => children.len(),
                    _ => 0,
                };
                count = count.checked_add(added).ok_or(E::Limit)?;
            }
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            let mut sources = Vec::new();
            sources.try_reserve_exact(count).map_err(|_| E::Limit)?;
            for node in &request.graph.nodes {
                k.unit()?;
                match &node.shape {
                    TypeShape::Record { fields, .. } => {
                        for field in fields {
                            k.unit()?;
                            for role in [R::Project, R::Update] {
                                sources.push((
                                    OperationSource {
                                        node,
                                        role,
                                        member: Some(std::borrow::Cow::Borrowed(
                                            field.name.as_str(),
                                        )),
                                    },
                                    field.ty,
                                    field.optional,
                                ));
                            }
                        }
                    }
                    TypeShape::Tuple(children) => {
                        for (index, child) in children.iter().enumerate() {
                            let member = super::super::tuple_member(index, k)?;
                            sources.push((
                                OperationSource {
                                    node,
                                    role: R::Project,
                                    member: Some(std::borrow::Cow::Owned(member)),
                                },
                                *child,
                                false,
                            ));
                        }
                    }
                    TypeShape::Newtype { underlying, .. } => {
                        sources.push((
                            OperationSource {
                                node,
                                role: R::Project,
                                member: None,
                            },
                            *underlying,
                            false,
                        ));
                    }
                    _ => {}
                }
            }
            Ok(sources)
        },
        rejected,
    )?;
    owner.admit_items(sources.len() as u64)?;
    let mut result = Vec::new();
    if result.try_reserve_exact(sources.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for (source, child, optional) in sources {
        let plan = view.with_checked_metadata(
            owner,
            |request, closure, _, k| {
                let field = if optional {
                    presence(child, request, closure, k)?
                } else {
                    ReferencePlan::Graph(child)
                };
                let update = source.role == R::Update;
                let count = if update { 2 } else { 1 };
                k.admit_items(count).map_err(|_| E::Limit)?;
                let mut parameters = Vec::new();
                parameters
                    .try_reserve_exact(count as usize)
                    .map_err(|_| E::Limit)?;
                parameters.push(ParameterPlan {
                    reference: ReferencePlan::Graph(source.node.id),
                    ownership: Ownership::Borrow,
                });
                if update {
                    parameters.push(ParameterPlan {
                        reference: field,
                        ownership: Ownership::Value,
                    });
                }
                Ok(SignaturePlan {
                    parameters,
                    returns: if update {
                        ReferencePlan::Graph(source.node.id)
                    } else {
                        field
                    },
                    return_ownership: ReturnOwnership::Value,
                })
            },
            rejected,
        )?;
        let signature = actual_signature::materialize_plan(&plan, owner)?;
        result.push(PlannedOperation { source, signature });
    }
    owner.poll()?;
    Ok(result)
}
