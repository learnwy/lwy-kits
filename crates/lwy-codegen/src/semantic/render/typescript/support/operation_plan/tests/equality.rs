//! Requested Eq derives use actual Boolean definitions and two borrowed operands.
use super::super::plans::{model::*, references, signatures::rejected};
use crate::semantic::render::typescript::{actual_signature, signature_plan::*};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
    },
    target_types::ValueOperationRoleV1 as R,
};

pub(in crate::semantic::render::typescript) fn equality<'a>(
    view: &'a PreparedTargetTypeViewV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<PlannedOperation<'a>>, SourceTypeRenderErrorV1> {
    let nodes = view.with_checked_metadata(
        owner,
        |request, _, _, k| {
            k.admit_items(request.graph.nodes.len() as u64)
                .map_err(|_| E::Limit)?;
            let mut nodes = Vec::new();
            nodes
                .try_reserve_exact(request.graph.nodes.len())
                .map_err(|_| E::Limit)?;
            for node in &request.graph.nodes {
                k.unit()?;
                for derive in &node.derives {
                    if k.compare_bytes(derive.protocol.as_bytes(), b"Eq")?.is_eq() {
                        nodes.push(node);
                    }
                }
            }
            Ok(nodes)
        },
        rejected,
    )?;
    owner.admit_items(nodes.len() as u64)?;
    let mut result = Vec::new();
    if result.try_reserve_exact(nodes.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for node in nodes {
        let plan = view.with_checked_metadata(
            owner,
            |request, closure, _, k| {
                let returns = references::scalar(ScalarKind::Bool, request, closure, k)?;
                k.admit_items(2).map_err(|_| E::Limit)?;
                let mut parameters = Vec::new();
                parameters.try_reserve_exact(2).map_err(|_| E::Limit)?;
                for _ in 0..2 {
                    k.unit()?;
                    parameters.push(ParameterPlan {
                        reference: ReferencePlan::Graph(node.id),
                        ownership: Ownership::Borrow,
                    });
                }
                Ok(SignaturePlan {
                    parameters,
                    returns,
                    return_ownership: ReturnOwnership::Value,
                })
            },
            rejected,
        )?;
        let signature = actual_signature::materialize_plan(&plan, owner)?;
        result.push(PlannedOperation {
            source: OperationSource {
                node,
                role: R::Equal,
                member: None,
            },
            signature,
        });
    }
    owner.poll()?;
    Ok(result)
}
