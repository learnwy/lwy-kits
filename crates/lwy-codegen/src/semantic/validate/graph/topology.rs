//! Iterative SCC and least-fixed-point inhabitance, independent of native layout.
use crate::semantic::graph::*;
use crate::semantic::validate::core::{Budget, RenderRejected, ValidationIssue, values::require};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
pub(super) fn validate(
    nodes: &BTreeMap<TypeId, &TypeNode>,
    budget: &mut Budget,
) -> Result<(), RenderRejected> {
    let mut edges = BTreeMap::new();
    for (id, node) in nodes {
        budget.charge(1)?;
        let refs = budget.references(&node.shape)?;
        edges.insert(*id, refs);
    }
    let mut reverse: BTreeMap<TypeId, Vec<TypeId>> = BTreeMap::new();
    for (id, refs) in &edges {
        budget.charge(refs.len())?;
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
            budget.charge(edges[&id].len())?;
            stack.push((id, true));
            stack.extend(edges[&id].iter().rev().map(|dep| (*dep, false)));
        }
    }
    let mut inhabited = BTreeSet::new();
    budget.charge(nodes.len())?;
    let mut queue: VecDeque<_> = nodes.keys().copied().collect();
    while let Some(id) = queue.pop_front() {
        budget.charge(1)?;
        if inhabited.contains(&id) {
            continue;
        }
        budget.charge(edges[&id].len())?;
        budget.charge(nodes[&id].shape.reference_groups_len())?;
        if !has_base(&nodes[&id].shape, &inhabited) {
            continue;
        }
        inhabited.insert(id);
        let dependents = reverse.get(&id).map_or(&[][..], Vec::as_slice);
        budget.charge(dependents.len())?;
        queue.extend(dependents.iter().copied());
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
            let dependents = reverse.get(&id).map_or(&[][..], Vec::as_slice);
            budget.charge(dependents.len())?;
            component.push(id);
            stack.extend(dependents.iter().copied());
        }
        if component.len() == 1 {
            budget.charge(edges[&id].len())?;
        }
        if component.len() == 1 && !edges[&id].contains(&id) {
            continue;
        }
        let mut instances = BTreeMap::new();
        for id in component {
            require(inhabited.contains(&id), ValidationIssue::Unproductive)?;
            if let Some(identity) = nodes[&id].shape.identity() {
                budget.charge(identity.argument_order.len())?;
                let args = (
                    &identity.type_arguments,
                    &identity.const_arguments,
                    &identity.argument_order,
                );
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
