//! Shared checked graph transforms keep the same affine fixed point on every route.
use super::*;
use crate::semantic::target_resource::{CheckedTargetGraphV1, closed_wire::Kernel};

pub(in crate::semantic::render::typescript) fn transform<'a>(
    graph: CheckedTargetGraphV1<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<TypeIr<'a>>, TargetResourceReadErrorV1> {
    let request = graph.request();
    k.admit_items(request.graph.nodes.len() as u64)
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    let nodes = &request.graph.nodes;
    let mut affine = Vec::new();
    affine
        .try_reserve_exact(nodes.len())
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    for node in nodes {
        k.unit()?;
        affine.push(matches!(
            node.shape,
            TypeShape::Task { .. } | TypeShape::Resource(_) | TypeShape::Stream { .. }
        ));
    }
    loop {
        let mut changed = false;
        for (index, node) in nodes.iter().enumerate() {
            k.unit()?;
            if affine[index] {
                continue;
            }
            let success = match node.shape {
                TypeShape::Option(value) => Some(value),
                TypeShape::Result { ok, .. } => Some(ok),
                TypeShape::Outcome { success, .. } => Some(success),
                _ => None,
            };
            if let Some(success) = success {
                let mut child = None;
                for (position, candidate) in nodes.iter().enumerate() {
                    k.unit()?;
                    if candidate.id == success {
                        child = Some(position);
                        break;
                    }
                }
                let position = child.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                if affine[position] {
                    affine[index] = true;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(request.graph.nodes.len())
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    for (index, node) in nodes.iter().enumerate() {
        k.unit()?;
        output.push(TypeIr {
            id: node.id,
            origin: node.origin,
            derives: &node.derives,
            storage: storage(&node.shape, affine[index]),
        });
    }
    Ok(output)
}
