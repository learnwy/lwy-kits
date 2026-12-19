//! Controlled frozen helper metadata laws, shared by resource and Range admission.
use super::super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
use crate::semantic::{graph::*, request::*};
fn mapped(error: E) -> E {
    if error == E::Limit {
        error
    } else {
        E::HelperMismatch
    }
}
fn ascii(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if value.is_empty() {
        return Err(E::HelperMismatch);
    }
    for byte in value.bytes() {
        k.unit()?;
        if !byte.is_ascii_alphanumeric() && !b"._-/:@".contains(&byte) {
            return Err(E::HelperMismatch);
        }
    }
    Ok(())
}
fn digest(value: &Digest, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if value.0.len() != 64 {
        return Err(E::HelperMismatch);
    }
    for byte in value.0.bytes() {
        k.unit()?;
        if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
            return Err(E::HelperMismatch);
        }
    }
    Ok(())
}
fn revision(value: &Revision, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    ascii(&value.component, k)?;
    if value.major == 0 {
        return Err(E::HelperMismatch);
    }
    digest(&value.content, k)
}
fn abi(value: &RenderAbiContract, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    ascii(&value.id, k)?;
    ascii(&value.target_triple, k)?;
    if value.major == 0 || !matches!(value.pointer_bits, 16 | 32 | 64) || value.byte_bits != 8 {
        return Err(E::HelperMismatch);
    }
    if let Some(allocator) = &value.allocator_id {
        ascii(allocator, k)?;
    }
    revision(&value.thread_contract, k)
}
pub(in crate::semantic::target_resource) fn validate(
    contracts: &[HelperContract],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.order(contracts, |contract| &contract.id)
        .map_err(mapped)?;
    for contract in contracts {
        k.unit()?;
        ascii(&contract.id, k)?;
        revision(&contract.revision, k)?;
        revision(&contract.algorithm_revision, k)?;
        if contract.public_entry.is_empty()
            || contract.symbols.is_empty()
            || contract.catalogue_leaves.is_empty()
        {
            return Err(E::HelperMismatch);
        }
        let mut scalars = contract.public_entry.chars();
        loop {
            k.unit()?;
            let Some(scalar) = scalars.next() else {
                break;
            };
            if scalar.is_control() {
                return Err(E::HelperMismatch);
            }
        }
        k.order(&contract.symbols, |symbol| &symbol.id)
            .map_err(mapped)?;
        for symbol in &contract.symbols {
            k.unit()?;
            ascii(&symbol.id, k)?;
            if let Some(value) = &symbol.abi {
                abi(value, k)?;
            }
        }
        k.order(&contract.data_revisions, |value| &value.component)
            .map_err(mapped)?;
        for value in &contract.data_revisions {
            k.unit()?;
            revision(value, k)?;
        }
        k.order(&contract.catalogue_leaves, |value| value)
            .map_err(mapped)?;
        for leaf in &contract.catalogue_leaves {
            ascii(leaf, k)?;
        }
        k.order(&contract.transitive, |value| &value.contract_id)
            .map_err(mapped)?;
    }
    Ok(())
}
