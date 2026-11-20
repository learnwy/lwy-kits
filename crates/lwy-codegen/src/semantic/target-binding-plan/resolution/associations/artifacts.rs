//! Resolve declaration witnesses against their exact artifact bytes and origins.
use super::super::super::*;
use super::lookup::Lookups;
use crate::semantic::{
    target_resource::{ArtifactRefV1, TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
use TargetBindingReadErrorV1 as E;

pub(in crate::semantic::target_binding_plan) fn artifact(
    reference: &ArtifactRefV1,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.path(&reference.path)?;
    let bytes = inputs.artifacts.get(&reference.path).ok_or(R::Integrity)?;
    let digest = k.digest(bytes).map_err(|_| R::Limit)?;
    if reference.bytes != bytes.len() as u64 || !k.equal(&digest, &reference.content)? {
        return Err(R::Integrity.into());
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn verified_bytes<'a>(
    reference: &ArtifactRefV1,
    inputs: &TargetBindingInputsV1<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a [u8], E> {
    k.path(&reference.path)?;
    let bytes = inputs.artifacts.get(&reference.path).ok_or(R::Integrity)?;
    if reference.bytes != bytes.len() as u64 {
        return Err(R::Integrity.into());
    }
    Ok(bytes)
}

pub(in crate::semantic::target_binding_plan) fn declared<'a>(
    package: &NativePackageRef,
    module: &[String],
    name: &str,
    inputs: &TargetBindingInputsV1<'a>,
    lookup: Option<&Lookups<'a>>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a BindingArtifactInputV1<'a>, E> {
    if !k.equal(package, &inputs.package.package)?
        && !k.contains(&inputs.package.dependencies, package)?
    {
        return Err(R::HelperMismatch.into());
    }
    let item = if let Some(lookup) = lookup {
        lookup.declaration(inputs, package, module, name, k)?
    } else {
        let mut found = None;
        for item in inputs.declarations_in_artifacts {
            k.unit()?;
            if k.equal(item.package, package)?
                && modules(module, &item.symbol.module, k)?
                && super::super::super::syntax::same(name, &item.symbol.name, k)?
            {
                if found.is_some() {
                    return Err(R::DuplicateKey.into());
                }
                found = Some(item);
            }
        }
        found.ok_or(R::SymbolMismatch)?
    };
    let resource = inputs.resource.admitted_data();
    let file = if let Some(lookup) = lookup {
        lookup.file(inputs, item.symbol, k)?
    } else {
        k.find(&resource.artifacts, &item.symbol.artifact, |a| &a.path)?
            .ok_or(R::Integrity)?
    };
    if !matches!(
        file.kind,
        crate::semantic::symbol::ArtifactKind::TargetSource
            | crate::semantic::symbol::ArtifactKind::Header
    ) {
        return Err(R::SymbolMismatch.into());
    }
    let bytes = if lookup.is_some() {
        verified_bytes(file, inputs, k)?
    } else {
        artifact(file, inputs, k)?;
        inputs.artifacts.get(&file.path).ok_or(R::Integrity)?
    };
    k.unit()?;
    if item.declaration_start >= item.declaration_end || item.declaration_end > bytes.len() as u64 {
        return Err(R::SymbolMismatch.into());
    }
    let origin = if let Some(lookup) = lookup {
        lookup.origins.find(item.origin, k)?
    } else {
        k.find(&resource.origins.entries, &item.origin, |o| &o.id)?
    };
    if origin.is_none() {
        return Err(R::SymbolMismatch.into());
    }
    for boundary in [item.declaration_start, item.declaration_end] {
        k.unit()?;
        if let Some(byte) = bytes.get(boundary as usize) {
            if byte & 0xc0 == 0x80 {
                return Err(R::SymbolMismatch.into());
            }
        }
    }
    // Existing type-operation associations, when shared, must remain identical.
    let shared = if let Some(lookup) = lookup {
        lookup.symbol(inputs, item.symbol, k)?
    } else {
        k.find(&resource.symbol_bindings, item.symbol, |s| &s.target)?
    };
    if let Some(actual) = shared {
        if actual.declaration_start != item.declaration_start
            || actual.declaration_end != item.declaration_end
            || actual.origin != item.origin
        {
            return Err(R::SymbolMismatch.into());
        }
    }
    Ok(item)
}
pub(in crate::semantic::target_binding_plan) fn modules(
    a: &[String],
    b: &[String],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        if !super::super::super::syntax::same(a, b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
