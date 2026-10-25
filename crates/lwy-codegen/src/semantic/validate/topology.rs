//! Iterative SCC and least-fixed-point inhabitance, independent of native layout.
use super::{Budget, RenderRejected, ValidationIssue, values::require};
use crate::semantic::graph::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
pub(super) fn validate(
    nodes: &BTreeMap<TypeId, &TypeNode>,
    budget: &mut Budget,
) -> Result<(), RenderRejected> {
    let edges: BTreeMap<_, _> = nodes
        .iter()
        .map(|(id, n)| (*id, n.shape.references()))
        .collect();
    let mut reverse: BTreeMap<TypeId, Vec<TypeId>> = BTreeMap::new();
    for (id, refs) in &edges {
        for dep in refs {
            reverse.entry(*dep).or_default().push(*id);
        }
    }
    let mut seen = BTreeSet::new();
    let mut order = vec![];
    for id in nodes.keys() {
        let mut stack = vec![(*id, false)];
        while let Some((id, exit)) = stack.pop() {
            budget.charge(1)?;
            if exit {
                order.push(id);
                continue;
            }
            if !seen.insert(id) {
                continue;
            }
            stack.push((id, true));
            stack.extend(edges[&id].iter().rev().map(|dep| (*dep, false)));
        }
    }
    let mut inhabited = BTreeSet::new();
    let mut queue: VecDeque<_> = nodes.keys().copied().collect();
    while let Some(id) = queue.pop_front() {
        budget.charge(1 + edges[&id].len())?;
        if inhabited.contains(&id) || !has_base(&nodes[&id].shape, &inhabited) {
            continue;
        }
        inhabited.insert(id);
        queue.extend(reverse.get(&id).into_iter().flatten().copied());
    }
    seen.clear();
    for id in order.into_iter().rev() {
        if seen.contains(&id) {
            continue;
        }
        let mut stack = vec![id];
        let mut component = vec![];
        while let Some(id) = stack.pop() {
            budget.charge(1)?;
            if !seen.insert(id) {
                continue;
            }
            component.push(id);
            stack.extend(reverse.get(&id).into_iter().flatten().copied());
        }
        if component.len() == 1 && !edges[&id].contains(&id) {
            continue;
        }
        let mut instances = BTreeMap::new();
        for id in component {
            require(inhabited.contains(&id), ValidationIssue::Unproductive)?;
            if let Some(identity) = nodes[&id].shape.identity() {
                let args = (&identity.type_arguments, &identity.const_arguments);
                if let Some(prior) = instances.insert(&identity.declaration, args) {
                    require(prior == args, ValidationIssue::ExpansiveRecursion)?;
                }
            }
        }
    }
    Ok(())
}
fn has_base(shape: &TypeShape, yes: &BTreeSet<TypeId>) -> bool {
    use TypeShape::*;
    match shape {
        Scalar(ScalarKind::Never) => false,
        Tuple(ts) => ts.iter().all(|t| yes.contains(t)),
        Array { element, length } => *length == 0 || yes.contains(element),
        Record { fields, .. } => fields.iter().all(|f| f.optional || yes.contains(&f.ty)),
        Enum { cases, .. } => !cases.is_empty(),
        Union { cases, .. } => cases
            .iter()
            .any(|c| c.fields.iter().all(|f| f.optional || yes.contains(&f.ty))),
        Newtype { underlying, .. } => yes.contains(underlying),
        Result { ok, error } => yes.contains(ok) || yes.contains(error),
        // Empty collections and absence cases supply bases; functions are finite code values.
        _ => true,
    }
}
