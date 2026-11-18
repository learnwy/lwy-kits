//! Exact helper closure and revision reconciliation.
use super::{Budget, RenderRejectCode, RenderRejected, ValidationIssue, reject, values::*};
use crate::semantic::request::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
pub(super) fn validate(
    contracts: &[HelperContract],
    budget: &mut Budget,
) -> Result<Vec<HelperRequirement>, RenderRejected> {
    let mut index = BTreeMap::new();
    budget.charge(contracts.len())?;
    for c in contracts {
        require(
            ascii_id(&c.id)
                && revision(&c.revision)
                && revision(&c.algorithm_revision)
                && !c.public_entry.is_empty()
                && !c.public_entry.chars().any(char::is_control)
                && !c.symbols.is_empty()
                && !c.catalogue_leaves.is_empty(),
            ValidationIssue::Helper,
        )?;
        require(
            index.insert(c.id.as_str(), c).is_none(),
            ValidationIssue::Helper,
        )?;
        let mut symbols = BTreeSet::new();
        budget.charge(c.symbols.len() + c.data_revisions.len() + c.catalogue_leaves.len())?;
        for s in &c.symbols {
            require(
                ascii_id(&s.id)
                    && symbols.insert(&s.id)
                    && s.abi.as_ref().is_none_or(|a| abi(a, false)),
                ValidationIssue::Helper,
            )?;
            super::declarations::validate(&s.signature, budget)?;
        }
        let mut revisions = BTreeSet::new();
        require(
            c.data_revisions
                .iter()
                .all(|r| revision(r) && revisions.insert(&r.component)),
            ValidationIssue::Helper,
        )?;
        let mut leaves = BTreeSet::new();
        require(
            c.catalogue_leaves
                .iter()
                .all(|s| ascii_id(s) && leaves.insert(s)),
            ValidationIssue::Helper,
        )?;
    }
    let mut indegree = BTreeMap::new();
    let mut users: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for c in contracts {
        let mut seen = BTreeSet::new();
        budget.charge(c.transitive.len())?;
        for needed in &c.transitive {
            check_requirement(needed, &index)?;
            require(seen.insert(&needed.contract_id), ValidationIssue::Helper)?;
            budget.charge(needed.symbols.len())?;
            users.entry(&needed.contract_id).or_default().push(&c.id);
        }
        indegree.insert(c.id.as_str(), c.transitive.len());
    }
    let mut ready: VecDeque<_> = indegree
        .iter()
        .filter(|(_, n)| **n == 0)
        .map(|(id, _)| *id)
        .collect();
    let mut visited = 0;
    while let Some(id) = ready.pop_front() {
        budget.charge(1)?;
        visited += 1;
        for user in users.get(id).into_iter().flatten() {
            if let Some(n) = indegree.get_mut(user) {
                *n -= 1;
                if *n == 0 {
                    ready.push_back(*user);
                }
            }
        }
    }
    require(visited == contracts.len(), ValidationIssue::Helper)?;
    Ok(index
        .into_values()
        .map(|c| {
            let mut symbols: Vec<_> = c.symbols.iter().map(|s| s.id.clone()).collect();
            symbols.sort();
            HelperRequirement {
                contract_id: c.id.clone(),
                revision: c.revision.clone(),
                symbols,
            }
        })
        .collect())
}
pub(crate) fn check_requirement(
    needed: &HelperRequirement,
    index: &BTreeMap<&str, &HelperContract>,
) -> Result<(), RenderRejected> {
    let missing = || {
        reject(
            RenderRejectCode::MissingHelper,
            ValidationIssue::Helper,
            None,
        )
    };
    let c = index.get(needed.contract_id.as_str()).ok_or_else(missing)?;
    if c.revision != needed.revision {
        return Err(reject(
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Helper,
            None,
        ));
    }
    let mut seen = BTreeSet::new();
    require(!needed.symbols.is_empty(), ValidationIssue::Helper)?;
    for s in &needed.symbols {
        require(seen.insert(s), ValidationIssue::Helper)?;
        if !c.symbols.iter().any(|actual| actual.id == *s) {
            return Err(missing());
        }
    }
    Ok(())
}
