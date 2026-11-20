//! Request-local structural agreement, never a durable graph identity or fingerprint.
use super::super::{
    TargetResourceReadErrorV1 as E,
    graph::{references, rewrite},
    kernel::Kernel,
    wire::codec::wire_stack::Stack,
};
use crate::semantic::graph::*;
use std::collections::{BTreeMap, BTreeSet};
pub(in crate::semantic::target_resource) fn equal(
    start: TypeId,
    other: TypeId,
    nodes: &[TypeNode],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let mut index = BTreeMap::new();
    let mut zero = BTreeMap::new();
    for node in nodes {
        k.unit()?;
        index.insert(node.id, node);
        zero.insert(node.id, TypeId(0));
    }
    let mut pending = Stack::new();
    pending.push((start, other));
    let mut seen = BTreeSet::new();
    while let Some((left, right)) = pending.pop() {
        k.unit()?;
        if !seen.insert((left, right)) {
            continue;
        }
        let left = *index.get(&left).ok_or(E::MissingReference)?;
        let right = *index.get(&right).ok_or(E::MissingReference)?;
        let a = references(&left.shape, false, k)?;
        let b = references(&right.shape, false, k)?;
        if a.len() != b.len() {
            return Ok(false);
        }
        let mut a_shape = k.copy(&left.shape)?;
        let mut b_shape = k.copy(&right.shape)?;
        rewrite(&mut a_shape, &zero, k)?;
        rewrite(&mut b_shape, &zero, k)?;
        if !k.equal(&a_shape, &b_shape)? {
            return Ok(false);
        }
        let a_derives = k.order(&left.derives, |derive| &derive.protocol)?;
        let b_derives = k.order(&right.derives, |derive| &derive.protocol)?;
        if a_derives.len() != b_derives.len() {
            return Ok(false);
        }
        for (a, b) in a_derives.into_iter().zip(b_derives) {
            if !k.equal(&left.derives[a], &right.derives[b])? {
                return Ok(false);
            }
        }
        for (a, b) in a.into_iter().zip(b) {
            k.unit()?;
            pending.push((a, b));
        }
    }
    Ok(true)
}
pub(in crate::semantic::target_resource) fn identity(
    left: &ConcreteTypeIdentity,
    right: &ConcreteTypeIdentity,
    nodes: &[TypeNode],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if !k.equal(&left.declaration, &right.declaration)?
        || !k.equal(&left.const_arguments, &right.const_arguments)?
        || left.type_arguments.len() != right.type_arguments.len()
    {
        return Ok(false);
    }
    for (a, b) in left.type_arguments.iter().zip(&right.type_arguments) {
        if !equal(*a, *b, nodes, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
