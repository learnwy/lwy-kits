//! Ordinary retain/release never grants affine or static-descriptor cloning.
use super::super::plans::{model::*, references, signatures::rejected};
use crate::semantic::render::typescript::{
    actual_signature,
    representation::{self, StorageIr},
    signature_plan::*,
};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
    },
    target_types::ValueOperationRoleV1 as R,
};

fn ordinary(storage: &StorageIr<'_>) -> bool {
    match storage {
        StorageIr::Scalar(_)
        | StorageIr::Root(_)
        | StorageIr::Range { .. }
        | StorageIr::Codec { .. } => true,
        StorageIr::Opaque { role, .. } => *role != OpaqueRole::Slot,
        StorageIr::OwnedSum(_) | StorageIr::Affine { .. } | StorageIr::RuntimeToken { .. } => false,
    }
}

pub(in crate::semantic::render::typescript) fn lifecycle<'a>(
    view: &'a PreparedTargetTypeViewV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<PlannedOperation<'a>>, SourceTypeRenderErrorV1> {
    let storage = representation::type_ir(view, owner)?;
    let sources = view.with_checked_metadata(
        owner,
        |request, _, _, k| {
            let mut count = 0usize;
            for ty in &storage {
                k.unit()?;
                if ordinary(&ty.storage) {
                    count = count.checked_add(2).ok_or(E::Limit)?;
                }
            }
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            let mut sources = Vec::new();
            sources.try_reserve_exact(count).map_err(|_| E::Limit)?;
            for ty in &storage {
                k.unit()?;
                if !ordinary(&ty.storage) {
                    continue;
                }
                let node = k
                    .find(&request.graph.nodes, &ty.id, |node| &node.id)?
                    .ok_or(E::MissingReference)?;
                for role in [R::Clone, R::Release] {
                    sources.push(OperationSource {
                        node,
                        role,
                        member: None,
                    });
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
    for source in sources {
        let plan = view.with_checked_metadata(
            owner,
            |request, closure, _, k| {
                let (ownership, returns) = match source.role {
                    R::Clone => (Ownership::Borrow, ReferencePlan::Graph(source.node.id)),
                    R::Release => (
                        Ownership::Own,
                        references::scalar(ScalarKind::Unit, request, closure, k)?,
                    ),
                    _ => unreachable!("lifecycle source roles are closed"),
                };
                k.admit_items(1).map_err(|_| E::Limit)?;
                let mut parameters = Vec::new();
                parameters.try_reserve_exact(1).map_err(|_| E::Limit)?;
                parameters.push(ParameterPlan {
                    reference: ReferencePlan::Graph(source.node.id),
                    ownership,
                });
                Ok(SignaturePlan {
                    parameters,
                    returns,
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
