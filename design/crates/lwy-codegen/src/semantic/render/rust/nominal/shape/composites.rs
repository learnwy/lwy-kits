use crate::semantic::{
    graph::*,
    render::rust::text::Text,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn source(
    r: &TypeEmissionRequest,
    ready: &mut [bool],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    while ready.iter().any(|value| !value) {
        let mut changed = false;
        for (index, node) in r.graph.nodes.iter().enumerate() {
            k.unit()?;
            if ready[index] {
                continue;
            }
            let (method, children, length) = match node.shape {
                TypeShape::Range(t) => ("range", [Some(t), None], None),
                TypeShape::Set(t) => ("set", [Some(t), None], None),
                TypeShape::Map { key, value } => ("map", [Some(key), Some(value)], None),
                TypeShape::List(t) => ("list", [Some(t), None], None),
                TypeShape::Option(t) => ("option", [Some(t), None], None),
                TypeShape::Nullable(t) => ("nullable", [Some(t), None], None),
                TypeShape::Presence(t) => ("presence", [Some(t), None], None),
                TypeShape::Array { element, length } => {
                    ("array", [Some(element), None], Some(length))
                }
                TypeShape::Result { ok, error } => ("result", [Some(ok), Some(error)], None),
                TypeShape::Outcome { success, error } => {
                    ("outcome", [Some(success), Some(error)], None)
                }
                _ => return Err(E::HelperMismatch),
            };
            let mut all = true;
            for child in children.into_iter().flatten() {
                let mut found = false;
                for (slot, candidate) in r.graph.nodes.iter().enumerate() {
                    k.unit()?;
                    if candidate.id == child {
                        found = ready[slot];
                        break;
                    }
                }
                all &= found;
            }
            if !all {
                continue;
            }
            out.push("let s", k)?;
            out.unsigned(u64::from(node.id.0), k)?;
            out.push(" = host!(schema.", k)?;
            out.push(method, k)?;
            if let Some(n) = length {
                out.push("::<_, ", k)?;
                out.unsigned(n, k)?;
                out.push(">", k)?;
            }
            out.push("(work", k)?;
            for child in children.into_iter().flatten() {
                out.push(", &s", k)?;
                out.unsigned(u64::from(child.0), k)?;
            }
            out.push("));\n", k)?;
            ready[index] = true;
            changed = true;
        }
        if !changed {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
