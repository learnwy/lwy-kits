//! Exact contract, callable, import and transitive requirement joins.
use super::super::{kernel::Kernel, *};
use crate::semantic::request::*;
use TargetResourceReadErrorV1 as E;
fn contract<'a>(
    contracts: &'a [HelperContract],
    requirement: &HelperRequirement,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a HelperContract, E> {
    for contract in contracts {
        k.unit()?;
        if k.equal(&contract.id, &requirement.contract_id)? {
            if !k.equal(&contract.revision, &requirement.revision)? {
                return Err(E::HelperMismatch);
            }
            return Ok(contract);
        }
    }
    Err(E::HelperMismatch)
}
pub(in crate::semantic::target_resource) fn requirement(
    requirement: &HelperRequirement,
    contracts: &[HelperContract],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if requirement.symbols.is_empty() {
        return Err(E::HelperMismatch);
    }
    k.order(&requirement.symbols, |symbol| symbol)
        .map_err(|error| {
            if error == E::DuplicateKey {
                E::HelperMismatch
            } else {
                error
            }
        })?;
    let contract = contract(contracts, requirement, k)?;
    for symbol in &requirement.symbols {
        k.unit()?;
        let mut present = false;
        for declaration in &contract.symbols {
            if k.equal(symbol, &declaration.id)? {
                present = true;
                break;
            }
        }
        if !present {
            return Err(E::HelperMismatch);
        }
    }
    Ok(())
}
pub(in crate::semantic::target_resource) fn range_requirements(
    request: &TypeEmissionRequest,
    bindings: &[crate::semantic::range_protocol::RangeProtocolBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    super::helper_metadata::validate(&request.helper_contracts, k)?;
    k.order(&request.helper_contracts, |contract| &contract.id)
        .map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::HelperMismatch
            }
        })?;
    for binding in bindings {
        for selected in &binding.helpers {
            requirement(selected, &request.helper_contracts, k)?;
        }
    }
    for contract in &request.helper_contracts {
        k.unit()?;
        if contract.symbols.is_empty()
            || contract.catalogue_leaves.is_empty()
            || contract.public_entry.is_empty()
        {
            return Err(E::HelperMismatch);
        }
        k.order(&contract.symbols, |symbol| &symbol.id)?;
        for selected in &contract.transitive {
            requirement(selected, &request.helper_contracts, k)?;
        }
    }
    for (start, _) in request.helper_contracts.iter().enumerate() {
        let mut pending = super::super::wire::codec::wire_stack::Stack::new();
        let mut seen = std::collections::BTreeSet::new();
        pending.push(start);
        while let Some(index) = pending.pop() {
            k.unit()?;
            if !seen.insert(index) {
                continue;
            }
            for selected in &request.helper_contracts[index].transitive {
                for (next, contract) in request.helper_contracts.iter().enumerate() {
                    if k.equal(&selected.contract_id, &contract.id)? {
                        if next == start {
                            return Err(E::HelperMismatch);
                        }
                        pending.push(next);
                    }
                }
            }
        }
    }
    Ok(())
}
mod codec;

pub(in crate::semantic::target_resource) fn validate(
    resource: &TargetTypeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    validate_inner(resource, None, k)
}

/// Minor-3 source closure; existing direct imports retain their original checks.
pub(in crate::semantic::target_resource) fn validate_codec(
    resource: &TargetTypeResourceV1,
    codec: &CodecRuntimeResourceV1,
    artifacts: &super::super::graph::provenance::artifact_source::ArtifactSource<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    codec::references(resource, codec, artifacts, k)?;
    validate_inner(resource, Some(codec), k)
}

fn validate_inner(
    resource: &TargetTypeResourceV1,
    codec: Option<&CodecRuntimeResourceV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let contracts = &resource.request.helper_contracts;
    k.canonical(contracts, |contract| &contract.id)?;
    k.canonical(&resource.helper_imports, |import| &import.key)?;
    k.canonical(&resource.helper_requirements, |requirement| {
        &requirement.contract_id
    })?;
    for contract in contracts {
        k.unit()?;
        for required in &contract.transitive {
            requirement(required, contracts, k)?;
        }
    }
    // Repeated bounded reachability detects cycles without recursive contract expansion.
    for (start, _) in contracts.iter().enumerate() {
        let mut pending = super::super::wire::codec::wire_stack::Stack::new();
        pending.push(start);
        let mut seen = std::collections::BTreeSet::new();
        while let Some(index) = pending.pop() {
            k.unit()?;
            if !seen.insert(index) {
                continue;
            }
            for needed in &contracts[index].transitive {
                for (next, candidate) in contracts.iter().enumerate() {
                    k.unit()?;
                    if k.equal(&needed.contract_id, &candidate.id)? {
                        if next == start {
                            return Err(E::HelperMismatch);
                        }
                        pending.push(next);
                    }
                }
            }
        }
    }
    let mut required = Vec::new();
    let mut required_count = resource.api.requirements.len();
    for binding in &resource.range_bindings {
        k.unit()?;
        required_count = required_count
            .checked_add(binding.helpers.len())
            .ok_or(E::Limit)?;
    }
    required
        .try_reserve_exact(required_count)
        .map_err(|_| E::Limit)?;
    for item in &resource.api.requirements {
        requirement(item, contracts, k)?;
        required.push(item);
    }
    for binding in &resource.range_bindings {
        for item in &binding.helpers {
            requirement(item, contracts, k)?;
            required.push(item);
        }
    }
    for import in &resource.helper_imports {
        k.unit()?;
        let key = &import.key;
        let selected = k
            .find(contracts, &key.contract_id, |contract| &contract.id)?
            .ok_or(E::HelperMismatch)?;
        let symbol = k
            .find(&selected.symbols, &key.symbol, |symbol| &symbol.id)?
            .ok_or(E::HelperMismatch)?;
        if !k.equal(&selected.revision, &key.revision)?
            || !k.equal(&symbol.signature, &import.declaration)?
            || !k.equal(&symbol.abi, &import.abi)?
            || !k.equal(&selected.public_entry, &import.public_entry)?
            || import.module.is_empty()
        {
            return Err(E::HelperMismatch);
        }
        let mut owner = false;
        for declaration in &resource.declarations {
            if let DeclarationBodyV1::Callable { signature } = &declaration.body {
                if k.equal(&declaration.symbol.module.package, &import.package)?
                    && k.equal(signature, &import.declaration)?
                {
                    owner = true;
                    break;
                }
            }
        }
        if !owner {
            return Err(E::HelperMismatch);
        }
        for component in &import.module {
            k.ident(component).map_err(|error| {
                if error == E::Limit {
                    error
                } else {
                    E::HelperMismatch
                }
            })?;
        }
        k.ident(&import.name).map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::HelperMismatch
            }
        })?;
    }
    for binding in &resource.symbol_bindings {
        k.order(&binding.helpers, |key| key)?;
        for key in &binding.helpers {
            k.unit()?;
            let mut found = false;
            for import in &resource.helper_imports {
                if k.equal(key, &import.key)? {
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(E::HelperMismatch);
            }
        }
    }
    for item in &resource.helper_requirements {
        requirement(item, contracts, k)?;
    }
    // The combined closure includes every imported callable and every transitive requirement.
    for import in &resource.helper_imports {
        let merged = k
            .find(
                &resource.helper_requirements,
                &import.key.contract_id,
                |requirement| &requirement.contract_id,
            )?
            .ok_or(E::HelperMismatch)?;
        if !k.equal(&merged.revision, &import.key.revision)?
            || !k.contains(&merged.symbols, &import.key.symbol)?
        {
            return Err(E::HelperMismatch);
        }
    }
    for item in &required {
        let merged = k
            .find(
                &resource.helper_requirements,
                &item.contract_id,
                |requirement| &requirement.contract_id,
            )?
            .ok_or(E::HelperMismatch)?;
        if !k.equal(&merged.revision, &item.revision)? {
            return Err(E::HelperMismatch);
        }
        for symbol in &item.symbols {
            if !k.contains(&merged.symbols, symbol)? {
                return Err(E::HelperMismatch);
            }
        }
    }
    for item in &resource.helper_requirements {
        let selected = contract(contracts, item, k)?;
        for needed in &selected.transitive {
            let merged = k
                .find(
                    &resource.helper_requirements,
                    &needed.contract_id,
                    |candidate| &candidate.contract_id,
                )?
                .ok_or(E::HelperMismatch)?;
            if !k.equal(&merged.revision, &needed.revision)? {
                return Err(E::HelperMismatch);
            }
            for symbol in &needed.symbols {
                if !k.contains(&merged.symbols, symbol)? {
                    return Err(E::HelperMismatch);
                }
            }
        }
        for symbol in &item.symbols {
            let mut imported = false;
            for import in &resource.helper_imports {
                if k.equal(&item.contract_id, &import.key.contract_id)?
                    && k.equal(symbol, &import.key.symbol)?
                {
                    imported = true;
                    break;
                }
            }
            if !imported {
                if let Some(codec) = codec {
                    imported = codec::supplies(resource, codec, item, symbol, k)?;
                }
            }
            if !imported {
                return Err(E::HelperMismatch);
            }
            let mut used = false;
            for root in &required {
                if k.equal(&root.contract_id, &item.contract_id)?
                    && k.contains(&root.symbols, symbol)?
                {
                    used = true;
                    break;
                }
            }
            for binding in &resource.symbol_bindings {
                for key in &binding.helpers {
                    if k.equal(&key.contract_id, &item.contract_id)?
                        && k.equal(&key.symbol, symbol)?
                    {
                        used = true;
                    }
                }
            }
            for owner in &resource.helper_requirements {
                let source = contract(contracts, owner, k)?;
                for needed in &source.transitive {
                    if k.equal(&item.contract_id, &needed.contract_id)?
                        && k.contains(&needed.symbols, symbol)?
                    {
                        used = true;
                    }
                }
            }
            if !used {
                return Err(E::HelperMismatch);
            }
        }
    }
    Ok(())
}
