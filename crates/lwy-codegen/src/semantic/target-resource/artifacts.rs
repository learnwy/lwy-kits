//! Integrity, confined paths, provenance and actual UTF-8 declaration spans.
use super::{kernel::Kernel, *};
use crate::semantic::{render_control::render_digest_v1, symbol::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeSet;
pub(super) fn validate(
    resource: &TargetTypeResourceV1,
    bundle: &super::artifact_source::ArtifactSource<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.canonical(&resource.artifacts, |artifact| &artifact.path)?;
    let mut total = 0u64;
    if resource.artifacts.len().checked_add(1).ok_or(E::Limit)?
        > resource.request.limits.artifact_files as usize
    {
        return Err(E::Limit);
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    let mut origins = BTreeSet::new();
    paths
        .try_reserve_exact(resource.artifacts.len())
        .map_err(|_| E::Limit)?;
    for origin in &resource.origins.entries {
        k.unit()?;
        if !origins.insert(origin.id) {
            return Err(E::DuplicateKey);
        }
    }
    for artifact in &resource.artifacts {
        k.unit()?;
        k.path(&artifact.path)?;
        if artifact.path == "lwy.target-type-resource.v1.json" {
            return Err(E::Integrity);
        }
        let folded = k.path_key(&artifact.path)?;
        for old in &paths {
            if k.work
                .compare_bytes(old, &folded)
                .map_err(|_| E::Limit)?
                .is_eq()
            {
                return Err(E::Integrity);
            }
        }
        paths.push(folded);
        let bytes = bundle.get(&artifact.path, k)?.ok_or(E::Integrity)?;
        if bytes.len() as u64 != artifact.bytes {
            return Err(E::Integrity);
        }
        total = total.checked_add(artifact.bytes).ok_or(E::Limit)?;
        if total > resource.request.limits.artifact_bytes {
            return Err(E::Limit);
        }
        let digest = render_digest_v1(bytes, k.work).map_err(|_| E::Limit)?;
        if !k.equal(&digest, &artifact.content)? {
            return Err(E::Integrity);
        }
        if matches!(
            artifact.kind,
            ArtifactKind::TargetSource | ArtifactKind::Header
        ) {
            utf8(bytes, k)?;
        }
        for origin in &artifact.origin_ids {
            k.unit()?;
            if !origins.contains(origin) {
                return Err(E::MissingReference);
            }
        }
    }
    let mut previous: Option<Vec<u8>> = None;
    for binding in &resource.symbol_bindings {
        let key = super::wire_write::encode_record(
            &[
                ("artifact", &binding.target.artifact),
                ("module", &binding.target.module),
                ("name", &binding.target.name),
            ],
            k.bytes,
            k.work,
        )?;
        if let Some(previous) = &previous {
            let order = k.work.compare_bytes(previous, &key).map_err(|_| E::Limit)?;
            if order.is_eq() {
                return Err(E::DuplicateKey);
            }
            if order.is_gt() {
                return Err(E::Encoding);
            }
        }
        previous = Some(key);
    }
    for binding in &resource.symbol_bindings {
        k.unit()?;
        k.ident(&binding.target.name)?;
        if binding.target.module.is_empty() {
            return Err(E::SymbolMismatch);
        }
        for component in &binding.target.module {
            k.ident(component)?;
        }
        let artifact = k
            .find(&resource.artifacts, &binding.target.artifact, |artifact| {
                &artifact.path
            })?
            .ok_or(E::SymbolMismatch)?;
        if !matches!(
            artifact.kind,
            ArtifactKind::TargetSource | ArtifactKind::Header
        ) || !origins.contains(&binding.origin)
            || !k.contains(&artifact.origin_ids, &binding.origin)?
        {
            return Err(E::SymbolMismatch);
        }
        let bytes = bundle.get(&artifact.path, k)?.ok_or(E::Integrity)?;
        let start = usize::try_from(binding.declaration_start).map_err(|_| E::SymbolMismatch)?;
        let end = usize::try_from(binding.declaration_end).map_err(|_| E::SymbolMismatch)?;
        if start >= end || end > bytes.len() || !boundary(bytes, start) || !boundary(bytes, end) {
            return Err(E::SymbolMismatch);
        }
    }
    for mapping in &resource.origins.mappings {
        k.unit()?;
        let artifact = k
            .find(&resource.artifacts, &mapping.artifact, |artifact| {
                &artifact.path
            })?
            .ok_or(E::SymbolMismatch)?;
        if !k.equal(&artifact.content, &mapping.artifact_content)?
            || mapping.generated.start > mapping.generated.end
            || mapping.generated.end > artifact.bytes
            || mapping.origins.is_empty()
        {
            return Err(E::SymbolMismatch);
        }
        for origin in &mapping.origins {
            k.unit()?;
            if !origins.contains(origin) {
                return Err(E::MissingReference);
            }
            if !k.contains(&artifact.origin_ids, origin)? {
                return Err(E::SymbolMismatch);
            }
        }
    }
    Ok(())
}
fn boundary(bytes: &[u8], at: usize) -> bool {
    at == bytes.len() || bytes.get(at).is_some_and(|byte| byte & 0xc0 != 0x80)
}
fn utf8(bytes: &[u8], k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let mut at = 0;
    while at < bytes.len() {
        k.unit()?;
        let width = match bytes[at] {
            0..=127 => 1,
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => return Err(E::SymbolMismatch),
        };
        let end = at.checked_add(width).ok_or(E::SymbolMismatch)?;
        let scalar = bytes.get(at..end).ok_or(E::SymbolMismatch)?;
        if std::str::from_utf8(scalar).is_err() {
            return Err(E::SymbolMismatch);
        }
        at = end;
    }
    Ok(())
}
pub(super) fn symbol<'a>(
    resource: &'a TargetTypeResourceV1,
    target: &EmittedSymbol,
    k: &mut Kernel<'_, '_>,
) -> Result<(usize, &'a SymbolBindingV1), E> {
    for (index, binding) in resource.symbol_bindings.iter().enumerate() {
        k.unit()?;
        if k.equal(&binding.target, target)? {
            return Ok((index, binding));
        }
    }
    Err(E::SymbolMismatch)
}
