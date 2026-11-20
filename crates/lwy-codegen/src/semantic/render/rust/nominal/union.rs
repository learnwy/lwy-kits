//! General union products share the original nominal field and argument owners.
use super::super::{
    names, representation as rep,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
pub(in crate::semantic::render::rust) fn general(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    case: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let TypeShape::Union { cases, .. } = &node.shape else {
        return Err(E::GraphInvalid);
    };
    let fields = &cases.get(case).ok_or(E::GraphInvalid)?.fields;
    if fields.is_empty() {
        return Ok(false);
    }
    if fields.len() != 1 || fields[0].optional {
        return Ok(true);
    }
    Ok(!matches!(
        rep::node(r, fields[0].ty, k)?.shape,
        TypeShape::Scalar(ScalarKind::UInt64)
    ) && !matches!(rep::node(r,fields[0].ty,k)?.shape,TypeShape::List(child) if child==node.id))
}
pub(in crate::semantic::render::rust) fn member(
    prefix: &str,
    id: TypeId,
    case: usize,
    index: usize,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(prefix, k)?;
    out.unsigned(u64::from(id.0), k)?;
    out.push("_", k)?;
    out.unsigned(case as u64, k)?;
    out.push("_", k)?;
    out.unsigned(index as u64, k)
}
pub(in crate::semantic::render::rust) fn projection(
    id: TypeId,
    case: usize,
    index: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    if index == 0 {
        return names::operation(id, "project", Some(case), k);
    }
    text::string(k, |out, k| {
        out.push(&names::operation(id, "project", Some(case), k)?, k)?;
        out.push("_field_", k)?;
        out.unsigned(index as u64, k)
    })
}
pub(super) fn schema(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    case: usize,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let TypeShape::Union { cases, .. } = &node.shape else {
        return Err(E::GraphInvalid);
    };
    let selected = &cases[case];
    out.push(" = host!(schema.case(work, &q", k)?;
    out.unsigned(u64::from(node.id.0), k)?;
    out.push(", CaseSpec { tag: ", k)?;
    out.literal(&selected.tag, k)?;
    out.push(", constructor: ", k)?;
    out.push(
        if selected.constructor_visibility == Visibility::Public {
            "Visibility::Public"
        } else {
            "Visibility::Private"
        },
        k,
    )?;
    out.push(" }, ", k)?;
    out.unsigned(selected.fields.len() as u64, k)?;
    out.push("));\n", k)?;
    for (index, field) in selected.fields.iter().enumerate() {
        member("let g", node.id, case, index, out, k)?;
        out.push(" = host!(schema.field(work, &c", k)?;
        out.unsigned(u64::from(node.id.0), k)?;
        out.push("_", k)?;
        out.unsigned(case as u64, k)?;
        out.push(", ", k)?;
        out.unsigned(index as u64, k)?;
        out.push(", ", k)?;
        super::shape::schema::field(r, field, out, k)?;
        out.push("));\n", k)?;
    }
    Ok(())
}
pub(super) fn definitions(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let TypeShape::Union { cases, .. } = &node.shape else {
        return Ok(());
    };
    for (case, selected) in cases.iter().enumerate() {
        if !general(r, node, case, k)? {
            continue;
        }
        for (index, field) in selected.fields.iter().enumerate() {
            member("pub u", node.id, case, index, out, k)?;
            out.push(": Field<", k)?;
            out.push(&names::ty(node.id, k)?, k)?;
            out.push("Marker, ", k)?;
            rep::field_kind(r, field, out, k)?;
            out.push(">,\n", k)?;
        }
    }
    Ok(())
}
pub(super) fn resolve(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let TypeShape::Union { cases, .. } = &node.shape else {
        return Ok(());
    };
    for (case, selected) in cases.iter().enumerate() {
        if !general(r, node, case, k)? {
            continue;
        }
        for (index, _) in selected.fields.iter().enumerate() {
            member("let u", node.id, case, index, out, k)?;
            out.push(" = checked!(registry.field(&", k)?;
            member("g", node.id, case, index, out, k)?;
            out.push("));\n", k)?;
        }
    }
    Ok(())
}
pub(super) fn initialize(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let TypeShape::Union { cases, .. } = &node.shape else {
        return Ok(());
    };
    for (case, selected) in cases.iter().enumerate() {
        if !general(r, node, case, k)? {
            continue;
        }
        for (index, _) in selected.fields.iter().enumerate() {
            member("u", node.id, case, index, out, k)?;
            out.push(",\n", k)?;
        }
    }
    Ok(())
}
