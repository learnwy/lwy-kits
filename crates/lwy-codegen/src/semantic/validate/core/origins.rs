//! Bounded provenance DAG validation.
use super::{Budget, RenderRejected, ValidationIssue, invalid, values::*};
use crate::semantic::request::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
pub(super) fn validate(table: &OriginTable, budget: &mut Budget) -> Result<(), RenderRejected> {
    require(
        table.schema == "lwy.origins" && table.major == 1 && table.minor == 0,
        ValidationIssue::Schema,
    )?;
    require(digest(&table.snapshot), ValidationIssue::Identity)?;
    budget.charge(table.entries.len())?;
    let mut indegree = BTreeMap::new();
    let mut children = BTreeMap::new();
    let mut files = BTreeMap::new();
    for e in &table.entries {
        require(
            indegree.insert(e.id, e.parents.len()).is_none(),
            ValidationIssue::Origin,
        )?;
        require(
            e.symbol.as_ref().is_none_or(symbol) && e.helper.as_ref().is_none_or(revision),
            ValidationIssue::Origin,
        )?;
        if let Some(s) = &e.source {
            require(
                package(&s.file.package)
                    && path(&s.file.path)
                    && digest(&s.revision.content)
                    && s.range.start <= s.range.end,
                ValidationIssue::Origin,
            )?;
            let key = (s.file.package.clone(), s.file.path.clone());
            if let Some(prior) = files.insert(key, &s.revision) {
                require(prior == &s.revision, ValidationIssue::Origin)?;
            }
        }
        require(
            e.transform != OriginTransform::Source || e.source.is_some(),
            ValidationIssue::Origin,
        )?;
        require(
            e.transform != OriginTransform::Helper || e.helper.is_some(),
            ValidationIssue::Origin,
        )?;
        let mut seen = BTreeSet::new();
        budget.charge(e.parents.len())?;
        for parent in &e.parents {
            require(seen.insert(parent), ValidationIssue::Origin)?;
            children.entry(*parent).or_insert_with(Vec::new).push(e.id);
        }
    }
    require(
        children.keys().all(|id| indegree.contains_key(id)),
        ValidationIssue::Origin,
    )?;
    let mut ready: VecDeque<_> = indegree
        .iter()
        .filter(|(_, n)| **n == 0)
        .map(|(id, _)| *id)
        .collect();
    let mut visited = 0;
    while let Some(id) = ready.pop_front() {
        budget.charge(1)?;
        visited += 1;
        for child in children.get(&id).into_iter().flatten() {
            let count = indegree
                .get_mut(child)
                .ok_or_else(|| invalid(ValidationIssue::Origin))?;
            *count -= 1;
            if *count == 0 {
                ready.push_back(*child);
            }
        }
    }
    require(visited == table.entries.len(), ValidationIssue::Origin)?;
    budget.charge(table.mappings.len())?;
    for m in &table.mappings {
        budget.charge(m.origins.len())?;
        require(
            path(&m.artifact)
                && digest(&m.artifact_content)
                && m.generated.start <= m.generated.end
                && !m.origins.is_empty()
                && m.origins.iter().all(|id| indegree.contains_key(id)),
            ValidationIssue::Origin,
        )?;
    }
    Ok(())
}
