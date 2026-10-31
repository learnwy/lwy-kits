//! Exact selected helper dependencies, with bounded symbol and cycle checks.
use super::TargetBindingReadErrorV1 as E;
use crate::semantic::{
    request::*,
    target_resource::{TargetResourceReadErrorV1 as R, closed_wire::*},
};
pub(super) fn requirement<'a>(
    requirement: &HelperRequirement,
    contracts: &'a [HelperContract],
    k: &mut Kernel<'_, '_>,
) -> Result<(usize, &'a HelperContract), E> {
    if requirement.symbols.is_empty() {
        return Err(R::HelperMismatch.into());
    }
    k.canonical(&requirement.symbols, |symbol| symbol)?;
    let mut found = None;
    for (index, contract) in contracts.iter().enumerate() {
        k.unit()?;
        if k.equal(&requirement.contract_id, &contract.id)? {
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some((index, contract));
        }
    }
    let (index, contract) = found.ok_or(R::HelperMismatch)?;
    if !k.equal(&requirement.revision, &contract.revision)?
        || !k.equal(&contract.id, &contract.revision.component)?
    {
        return Err(R::HelperMismatch.into());
    }
    k.order(&contract.symbols, |symbol| &symbol.id)?;
    for symbol in &requirement.symbols {
        if k.find(&contract.symbols, symbol, |item| &item.id)?
            .is_none()
        {
            return Err(R::HelperMismatch.into());
        }
    }
    Ok((index, contract))
}
/// Check the complete selected transitive closure and return its contract indexes.
pub(super) fn complete(
    requirements: &[HelperRequirement],
    roots: &[HelperRequirement],
    contracts: &[HelperContract],
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<usize>, E> {
    k.canonical(requirements, |r| &r.contract_id)?;
    k.order(contracts, |c| &c.id)?;
    k.admit_items(contracts.len() as u64)
        .map_err(|_| R::Limit)?;
    let mut states = Vec::new();
    states
        .try_reserve_exact(contracts.len())
        .map_err(|_| R::Limit)?;
    for _ in contracts {
        k.unit()?;
        states.push(0u8);
    }
    let mut tasks = Stack::new();
    for root in roots {
        k.unit()?;
        tasks.push((root, false));
    }
    while let Some((needed, exit)) = tasks.pop() {
        k.unit()?;
        let (index, contract) = requirement(needed, contracts, k)?;
        let carried = k
            .find(requirements, &needed.contract_id, |r| &r.contract_id)?
            .ok_or(R::HelperMismatch)?;
        if !k.equal(&carried.revision, &needed.revision)? {
            return Err(R::HelperMismatch.into());
        }
        for symbol in &needed.symbols {
            if !k.contains(&carried.symbols, symbol)? {
                return Err(R::HelperMismatch.into());
            }
        }
        if exit {
            states[index] = 2;
            continue;
        }
        if states[index] == 1 {
            return Err(R::HelperMismatch.into());
        }
        if states[index] == 2 {
            continue;
        }
        states[index] = 1;
        tasks.push((needed, true));
        k.canonical(&contract.transitive, |r| &r.contract_id)?;
        for next in &contract.transitive {
            k.unit()?;
            tasks.push((next, false));
        }
    }
    let mut used = Vec::new();
    used.try_reserve_exact(requirements.len())
        .map_err(|_| R::Limit)?;
    for carried in requirements {
        let (index, _) = requirement(carried, contracts, k)?;
        if states[index] != 2 {
            return Err(R::HelperMismatch.into());
        }
        // No extra symbol is allowed beyond a root or a reachable dependency request.
        for symbol in &carried.symbols {
            let mut wanted = false;
            for root in roots {
                k.unit()?;
                if k.equal(&root.contract_id, &carried.contract_id)?
                    && k.contains(&root.symbols, symbol)?
                {
                    wanted = true;
                }
            }
            for (other, contract) in contracts.iter().enumerate() {
                k.unit()?;
                if states[other] != 2 {
                    continue;
                }
                for dependency in &contract.transitive {
                    k.unit()?;
                    if k.equal(&dependency.contract_id, &carried.contract_id)?
                        && k.contains(&dependency.symbols, symbol)?
                    {
                        wanted = true;
                    }
                }
            }
            if !wanted {
                return Err(R::HelperMismatch.into());
            }
        }
        used.push(index);
    }
    Ok(used)
}
