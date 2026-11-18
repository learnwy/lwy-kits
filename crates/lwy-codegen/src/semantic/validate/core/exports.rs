//! Module mappings and explicit concrete native wrappers.
use super::{Budget, RenderRejected, ValidationIssue, values::*};
use crate::semantic::{graph::*, request::*};
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn validate(
    r: &TypeEmissionRequest,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    budget: &mut Budget,
) -> Result<(), RenderRejected> {
    if let Dialect::Kotlin { route, jvm_target } = &r.dialect {
        require(
            match route {
                KotlinRoute::Native => jvm_target.is_none(),
                _ => jvm_target.is_some_and(|v| v >= 8),
            },
            ValidationIssue::Export,
        )?;
    }
    budget.charge(r.module_names.len() + r.native_exports.len())?;
    let mut source = BTreeSet::new();
    let mut target = BTreeSet::new();
    for m in &r.module_names {
        require(
            module(&m.module) && !m.target.is_empty() && m.target.iter().all(|s| ident(s)),
            ValidationIssue::Name,
        )?;
        require(
            source.insert(&m.module) && target.insert(&m.target),
            ValidationIssue::Name,
        )?;
    }
    for n in nodes.values() {
        if let Some(i) = n.shape.identity() {
            require(
                source.contains(&i.declaration.module),
                ValidationIssue::Name,
            )?;
        }
    }
    for a in &r.graph.aliases {
        require(source.contains(&a.symbol.module), ValidationIssue::Name)?;
    }
    let mut exports = BTreeSet::new();
    let mut names = BTreeSet::new();
    for e in &r.native_exports {
        budget.charge(e.type_arguments.len())?;
        require(
            symbol(&e.function)
                && e.function.kind == DeclarationKind::Function
                && ident(&e.name)
                && abi(&e.abi, true)
                && source.contains(&e.function.module),
            ValidationIssue::Export,
        )?;
        require(
            matches!(
                nodes.get(&e.callable).map(|n| &n.shape),
                Some(TypeShape::Callable(_))
            ) && e.type_arguments.iter().all(|id| nodes.contains_key(id)),
            ValidationIssue::Export,
        )?;
        require(
            exports.insert((&e.function, &e.type_arguments, &e.const_arguments))
                && names.insert(&e.name),
            ValidationIssue::Name,
        )?;
    }
    Ok(())
}
