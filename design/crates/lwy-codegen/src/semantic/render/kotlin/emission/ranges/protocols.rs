//! Emit actual metered SDK protocol calls and index only the declarations that exist.
use crate::semantic::render::kotlin::{shape, text::Text};
use crate::semantic::{
    graph::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::kotlin::emission) struct Protocol {
    pub suffix: &'static str,
    pub role: ValueOperationRoleV1,
    pub result: TypeId,
    method: &'static str,
}

pub(in crate::semantic::render::kotlin::emission) fn selected(
    nodes: &[TypeNode],
    node: &TypeNode,
    k: &mut Kernel<'_, '_>,
) -> Result<[Option<Protocol>; 2], E> {
    let mut boolean = None;
    let mut order = None;
    for candidate in nodes {
        k.unit()?;
        match candidate.shape {
            TypeShape::Scalar(ScalarKind::Bool) => boolean = Some(candidate.id),
            TypeShape::Scalar(ScalarKind::Int32) => order = Some(candidate.id),
            _ => {}
        }
    }
    let mut result = [None; 2];
    // Never remains uninhabited; its containing empty values still have lawful protocols.
    if matches!(node.shape, TypeShape::Scalar(ScalarKind::Never)) {
        return Ok(result);
    }
    for (index, result_type, usage, suffix, role, method) in [
        (
            0,
            boolean,
            shape::WitnessUse::Equality,
            "_equal",
            ValueOperationRoleV1::Equal,
            "equalValues",
        ),
        (
            1,
            order,
            shape::WitnessUse::Order,
            "_compare",
            ValueOperationRoleV1::Compare,
            "compareValues",
        ),
    ] {
        if let Some(result_type) = result_type {
            if shape::witness_supported(nodes, node.id, 0, usage, k)? {
                result[index] = Some(Protocol {
                    suffix,
                    role,
                    result: result_type,
                    method,
                });
            }
        }
    }
    Ok(result)
}

pub(in crate::semantic::render::kotlin::emission) fn source(
    out: &mut Text,
    nodes: &[TypeNode],
    node: &TypeNode,
    protocol: Protocol,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    out.push("public fun ", k)?;
    shape::ty(out, node.id, k)?;
    out.push(protocol.suffix, k)?;
    out.push("(store: ValueStore, left: ", k)?;
    shape::ty(out, node.id, k)?;
    out.push(", right: ", k)?;
    shape::ty(out, node.id, k)?;
    out.push("): Call<", k)?;
    shape::ty(out, protocol.result, k)?;
    out.push("> = (", k)?;
    let nullable = shape::witness(out, nodes, node.id, k)?;
    out.push(").", k)?;
    out.push(protocol.method, k)?;
    out.push("(store, left, right)\n", k)?;
    Ok(nullable)
}
