//! Physical projection carriers shared by nominal fields and structural tuple members.
use crate::semantic::render::rust::{
    names, representation as rep,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

/// Convert only an original typed SDK root; never accept an erased host payload.
pub(in crate::semantic::render::rust) fn carrier(
    r: &TypeEmissionRequest,
    id: TypeId,
    optional: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let node = rep::node(r, id, k)?;
    let nominal = rep::identity(&node.shape).is_some();
    if !nominal && rep::stored(node) {
        return Ok(());
    }
    out.push(".map(|result| result.and_then(|root| { ", k)?;
    if optional {
        out.push("let Some(root) = root else { return Ok(None); }; ", k)?;
    }
    if nominal {
        out.push("let value = match entries.definitions.d", k)?;
        out.unsigned(u64::from(id.0), k)?;
        out.push(".adopt(work, root) { Ok(inner) => ", k)?;
        out.push(&names::ty(id, k)?, k)?;
        out.push(
            " { inner }, Err((error, root)) => { root.release(); return Err(error); } }; ",
            k,
        )?;
    } else {
        let unit = matches!(node.shape, TypeShape::Scalar(ScalarKind::Unit))
            || matches!(&node.shape, TypeShape::Tuple(items) if items.is_empty());
        out.push(
            if unit {
                "root.release(); let value = (); "
            } else {
                "let value = root.get(); root.release(); "
            },
            k,
        )?;
    }
    out.push(
        if optional {
            "Ok(Some(value)) }))"
        } else {
            "Ok(value) }))"
        },
        k,
    )
}

pub(in crate::semantic::render::rust) fn tuple(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    items: &[TypeId],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for (index, child) in items.iter().enumerate() {
        k.unit()?;
        let start = out.position();
        out.push("pub fn ", k)?;
        out.push(&names::operation(node.id, "project", Some(index), k)?, k)?;
        out.push("(work: &mut Work, entries: &crate::Entries, value: &", k)?;
        out.push(&names::ty(node.id, k)?, k)?;
        out.push(") -> HostCall<", k)?;
        out.push(&names::ty(*child, k)?, k)?;
        out.push("> { entries.definitions.e", k)?;
        out.unsigned(u64::from(node.id.0), k)?;
        out.push("_", k)?;
        out.unsigned(index as u64, k)?;
        out.push(".project(work, value)", k)?;
        carrier(r, *child, false, out, k)?;
        out.push(" }\n", k)?;
        let member = text::string(k, |out, k| out.unsigned(index as u64, k))?;
        out.declaration(
            node.id,
            crate::semantic::target_types::ValueOperationRoleV1::Project,
            Some(&member),
            start,
            super::emission_ir::RustResultV1::HostCall,
            super::emission_ir::RustContextV1::WorkEntries,
            k,
        )?;
    }
    Ok(())
}
