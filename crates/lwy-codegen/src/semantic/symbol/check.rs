//! Symbol completeness and collision checks over actual emitted bindings.
use super::*;
use crate::semantic::graph::{TypeShape, Visibility};
use crate::semantic::validate::{
    Budget, RenderRejectCode, RenderRejected, ValidatedRequest, ValidationIssue, reject,
    valid_artifact_path, valid_ident,
};
use std::collections::{BTreeMap, BTreeSet};
fn bad() -> RenderRejected {
    reject(
        RenderRejectCode::NameCollision,
        ValidationIssue::Symbol,
        None,
    )
}
/// Validate emitted names and exact requested role coverage. The target owner supplies required
/// keys for its real layout; this layer does not guess target constructors or accessor layouts.
/// Public aliases must be bound exactly once, with the original underlying TypeId.
pub fn validate_symbols(
    valid: &ValidatedRequest<'_>,
    required: &[SymbolKey],
    actual: &[TypeSymbol],
    aliases: &[AliasSymbol],
) -> Result<(), RenderRejected> {
    let mut budget = Budget::new(valid.request().limits.steps);
    budget.charge(required.len())?;
    budget.charge(actual.len())?;
    budget.charge(aliases.len())?;
    budget.charge(valid.request().graph.aliases.len())?;
    let alias_index: BTreeMap<_, _> = valid
        .request()
        .graph
        .aliases
        .iter()
        .map(|a| (&a.symbol, a))
        .collect();
    let mut wanted = BTreeSet::new();
    for key in required {
        if !key_valid(valid, key) || !wanted.insert(key) {
            return Err(bad());
        }
    }
    let mut keys = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut paths = BTreeMap::new();
    for binding in actual {
        if !key_valid(valid, &binding.key) || !keys.insert(&binding.key) {
            return Err(bad());
        }
        check_target(&binding.target, &mut names, &mut paths)?;
    }
    if !wanted.is_subset(&keys) {
        return Err(bad());
    }
    let mut alias_ids = BTreeSet::new();
    for binding in aliases {
        let Some(a) = alias_index.get(&binding.symbol) else {
            return Err(bad());
        };
        if a.target != binding.target || !alias_ids.insert(&binding.symbol) {
            return Err(bad());
        }
        check_target(&binding.emitted, &mut names, &mut paths)?;
    }
    if valid
        .request()
        .graph
        .aliases
        .iter()
        .any(|a| a.visibility == Visibility::Public && !alias_ids.contains(&a.symbol))
    {
        return Err(bad());
    }
    Ok(())
}
fn key_valid(valid: &ValidatedRequest<'_>, key: &SymbolKey) -> bool {
    let Some(node) = valid.node(key.ty) else {
        return false;
    };
    let Some(member) = &key.member else {
        return true;
    };
    if !valid_ident(member) || !matches!(key.role, SymbolRole::Constructor | SymbolRole::Accessor) {
        return false;
    }
    match &node.shape {
        TypeShape::Record { fields, .. } => {
            key.role == SymbolRole::Accessor && fields.iter().any(|f| f.name == *member)
        }
        TypeShape::Enum { cases, .. } => cases.iter().any(|c| c.name == *member),
        TypeShape::Union { cases, .. } => cases.iter().any(|c| {
            c.name == *member
                || (key.role == SymbolRole::Accessor && c.fields.iter().any(|f| f.name == *member))
        }),
        _ => false,
    }
}
fn check_target(
    target: &EmittedSymbol,
    names: &mut BTreeSet<(Vec<String>, String)>,
    paths: &mut BTreeMap<String, String>,
) -> Result<(), RenderRejected> {
    if target.module.is_empty()
        || !target.module.iter().all(|s| valid_ident(s))
        || !valid_ident(&target.name)
        || !valid_artifact_path(&target.artifact)
        || !names.insert((target.module.clone(), target.name.clone()))
    {
        return Err(bad());
    }
    let folded = target.artifact.to_lowercase();
    if let Some(prior) = paths.insert(folded, target.artifact.clone()) {
        if prior != target.artifact {
            return Err(bad());
        }
    }
    Ok(())
}
