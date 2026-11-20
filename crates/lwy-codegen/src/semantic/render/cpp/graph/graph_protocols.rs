//! Optional laws through the actual original graph and native schema closure.
use crate::semantic::render::cpp::graph::graph_model::Schema;
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
#[derive(Clone, Copy)]
pub(in crate::semantic::render::cpp) enum Law {
    Equality,
    Order,
}

pub(in crate::semantic::render::cpp) fn available(
    r: &TypeEmissionRequest,
    rows: &[Schema],
    root: usize,
    law: Law,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    k.admit_items(rows.len() as u64)?;
    let mut seen = Vec::new();
    seen.try_reserve_exact(rows.len()).map_err(|_| E::Limit)?;
    seen.resize(rows.len(), false);
    k.admit_items(1)?;
    let mut pending = Vec::new();
    pending.try_reserve(1).map_err(|_| E::Limit)?;
    pending.push(root);
    while let Some(at) = pending.pop() {
        k.unit()?;
        if seen[at] {
            continue;
        }
        seen[at] = true;
        let row = &rows[at];
        if let Some(id) = row.graph {
            let node = k
                .find(&r.graph.nodes, &id, |node| &node.id)?
                .ok_or(E::MissingReference)?;
            match &node.shape {
                TypeShape::Scalar(ScalarKind::Regex) | TypeShape::Callable(_) => return Ok(false),
                TypeShape::Scalar(ScalarKind::Json)
                | TypeShape::Range(_)
                | TypeShape::Map { .. }
                | TypeShape::Set(_)
                    if matches!(law, Law::Order) =>
                {
                    return Ok(false);
                }
                TypeShape::Record { .. }
                | TypeShape::Enum { .. }
                | TypeShape::Union { .. }
                | TypeShape::Newtype { .. } => {
                    // Nominal laws require the original accepted declaration.
                    // Storage shape alone never grants a trait.
                    let mut requested = false;
                    for derive in &node.derives {
                        k.admit_items(derive.protocol.len() as u64)?;
                        requested |= match law {
                            Law::Equality => {
                                matches!(derive.protocol.as_str(), "Eq" | "Hash" | "Ord")
                            }
                            Law::Order => derive.protocol == "Ord",
                        };
                    }
                    if !requested {
                        return Ok(false);
                    }
                }
                _ => {}
            }
        }
        // Includes zero-length arrays and Never: storage emptiness never excuses
        // an ineligible child. Never itself is lawful without a producing path.
        for child in row.children.iter().flatten() {
            k.admit_items(1)?;
            pending.try_reserve(1).map_err(|_| E::Limit)?;
            pending.push(*child);
        }
    }
    Ok(true)
}
