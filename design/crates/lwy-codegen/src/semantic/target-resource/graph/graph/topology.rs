//! Iterative productive-recursion and same-declaration instance checks.
use super::super::super::{
    TargetResourceReadErrorV1 as E, kernel::Kernel, wire::codec::wire_stack::Stack,
};
use super::references;
use crate::semantic::graph::*;
use std::collections::{BTreeMap, BTreeSet};
fn reaches(
    start: TypeId,
    end: TypeId,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let mut pending = Stack::new();
    let mut seen = BTreeSet::new();
    for child in references(&nodes[&start].shape, false, k)? {
        pending.push(child);
    }
    while let Some(id) = pending.pop() {
        k.unit()?;
        if id == end {
            return Ok(true);
        }
        if !seen.insert(id) {
            continue;
        }
        for child in references(&nodes[&id].shape, false, k)? {
            pending.push(child);
        }
    }
    Ok(false)
}
fn base(shape: &TypeShape, yes: &BTreeSet<TypeId>, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    use TypeShape::*;
    match shape {
        Scalar(ScalarKind::Never) => Ok(false),
        Tuple(values) => {
            for id in values {
                k.unit()?;
                if !yes.contains(id) {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Array { element, length } => {
            k.unit()?;
            Ok(*length == 0 || yes.contains(element))
        }
        Record { fields, .. } => {
            for field in fields {
                k.unit()?;
                if !field.optional && !yes.contains(&field.ty) {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Enum { cases, .. } => Ok(!cases.is_empty()),
        Union { cases, .. } => {
            for case in cases {
                let mut valid = true;
                for field in &case.fields {
                    k.unit()?;
                    valid &= field.optional || yes.contains(&field.ty);
                }
                if valid {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        Newtype { underlying, .. } => Ok(yes.contains(underlying)),
        Result { ok, error } => Ok(yes.contains(ok) || yes.contains(error)),
        _ => Ok(true),
    }
}
pub(in crate::semantic::target_resource) fn validate(
    nodes: &[TypeNode],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut index = BTreeMap::new();
    for node in nodes {
        k.unit()?;
        index.insert(node.id, node);
    }
    let mut yes = BTreeSet::new();
    loop {
        let before = yes.len();
        for node in nodes {
            k.unit()?;
            if !yes.contains(&node.id) && base(&node.shape, &yes, k)? {
                yes.insert(node.id);
            }
        }
        if before == yes.len() {
            break;
        }
    }
    for node in nodes {
        k.unit()?;
        if !yes.contains(&node.id) && reaches(node.id, node.id, &index, k)? {
            return Err(E::GraphInvalid);
        }
        if let Some(identity) = node.shape.identity() {
            for other in nodes {
                k.unit()?;
                if node.id >= other.id {
                    continue;
                }
                if let Some(second) = other.shape.identity() {
                    if k.equal(&identity.declaration, &second.declaration)?
                        && (!k.equal(&identity.type_arguments, &second.type_arguments)?
                            || !k.equal(&identity.const_arguments, &second.const_arguments)?
                            || !k.equal(&identity.argument_order, &second.argument_order)?)
                        && reaches(node.id, other.id, &index, k)?
                        && reaches(other.id, node.id, &index, k)?
                    {
                        return Err(E::GraphInvalid);
                    }
                }
            }
        }
    }
    Ok(())
}
