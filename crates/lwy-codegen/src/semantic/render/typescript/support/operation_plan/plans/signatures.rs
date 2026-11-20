//! Source constructor operands resolve only to original graph IDs or real carried support.
use super::{constructors::direct_constructors, model::*};
use crate::semantic::render::typescript::{
    actual_signature,
    representation::{self, StorageIr},
    signature_plan::*,
};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        DefinitionBodyV1, PreparedTargetTypeViewV1, ProjectedTypeShapeV1, SourceTargetWorkV1,
        TargetDefinitionClosureV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel,
    },
    validate::*,
};

pub(in crate::semantic::render::typescript) fn constructors<'a>(
    view: &'a PreparedTargetTypeViewV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<PlannedOperation<'a>>, SourceTypeRenderErrorV1> {
    let plans = view.with_checked_graph(owner, direct_constructors, rejected)?;
    let storage = representation::type_ir(view, owner)?;
    owner.admit_items(plans.len() as u64)?;
    let mut result = Vec::new();
    if result.try_reserve_exact(plans.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for source in plans {
        owner.unit()?;
        let signature = view.with_checked_metadata(
            owner,
            |request, closure, _, k| {
                let count = match &source.arguments {
                    ConstructorArguments::Empty => 0,
                    ConstructorArguments::Value(_) => 1,
                    ConstructorArguments::Tuple(values) => values.len(),
                    ConstructorArguments::Fields(fields) => fields.len(),
                };
                k.admit_items(count as u64).map_err(|_| E::Limit)?;
                let mut parameters = Vec::new();
                parameters.try_reserve_exact(count).map_err(|_| E::Limit)?;
                let mut append = |id, optional| -> Result<(), E> {
                    let reference = if optional {
                        presence(id, request, closure, k)?
                    } else {
                        ReferencePlan::Graph(id)
                    };
                    let mut selected = None;
                    for ty in &storage {
                        k.unit()?;
                        if ty.id == id {
                            selected = Some(ty);
                        }
                    }
                    let ty = selected.ok_or(E::MissingReference)?;
                    let ownership = if matches!(
                        ty.storage,
                        StorageIr::OwnedSum(_) | StorageIr::Affine { .. }
                    ) {
                        Ownership::Own
                    } else {
                        Ownership::Value
                    };
                    parameters.push(ParameterPlan {
                        reference,
                        ownership,
                    });
                    Ok(())
                };
                match &source.arguments {
                    ConstructorArguments::Empty => {}
                    ConstructorArguments::Value(id) => append(*id, false)?,
                    ConstructorArguments::Tuple(values) => {
                        for id in *values {
                            append(*id, false)?;
                        }
                    }
                    ConstructorArguments::Fields(fields) => {
                        for field in *fields {
                            append(field.ty, field.optional)?;
                        }
                    }
                }
                Ok(SignaturePlan {
                    parameters,
                    returns: ReferencePlan::Graph(source.node.id),
                    return_ownership: source.return_ownership,
                })
            },
            rejected,
        )?;
        let signature = actual_signature::materialize_plan(&signature, owner)?;
        result.push(PlannedOperation {
            source: OperationSource {
                node: source.node,
                role: source.role,
                member: source.member.map(std::borrow::Cow::Borrowed),
            },
            signature,
        });
    }
    owner.poll()?;
    Ok(result)
}

pub(in crate::semantic::render::typescript) fn presence<'a>(
    child: TypeId,
    request: &crate::semantic::request::TypeEmissionRequest,
    closure: &'a TargetDefinitionClosureV1,
    k: &mut Kernel<'_, '_>,
) -> Result<ReferencePlan<'a>, E> {
    for node in &request.graph.nodes {
        k.unit()?;
        if matches!(node.shape, TypeShape::Presence(id) if id == child) {
            return Ok(ReferencePlan::Graph(node.id));
        }
    }
    let child = k
        .find(&closure.type_map, &child, |entry| &entry.type_id)?
        .ok_or(E::MissingReference)?
        .definition;
    for definition in &closure.definitions {
        k.unit()?;
        if let DefinitionBodyV1::LibraryInstance {
            reference,
            shape: ProjectedTypeShapeV1::Presence(id),
            ..
        } = &definition.body
        {
            if *id == child {
                return Ok(ReferencePlan::Supplied(reference));
            }
        }
    }
    Err(E::MissingReference)
}

pub(in crate::semantic::render::typescript) fn rejected(error: E) -> RenderRejected {
    RenderRejected {
        code: match error {
            E::Limit => RenderRejectCode::Limit,
            E::MissingReference => RenderRejectCode::MissingHelper,
            _ => RenderRejectCode::ContractMismatch,
        },
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
