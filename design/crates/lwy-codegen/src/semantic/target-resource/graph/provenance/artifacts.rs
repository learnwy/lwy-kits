//! Integrity, confined paths, provenance and actual UTF-8 declaration spans.
use super::super::super::model::ordered_keys::OrderedKeys;
use super::super::super::{kernel::Kernel, *};
use super::provenance_table::OriginIndex;
use crate::semantic::{render_control::render_digest_v1, symbol::*};
use TargetResourceReadErrorV1 as E;
pub(in crate::semantic::target_resource) type SymbolIndex<'a> = OrderedKeys<'a, SymbolBindingV1>;
pub(in crate::semantic::target_resource) fn validate<'a>(
    resource: &'a TargetTypeResourceV1,
    bundle: &super::artifact_source::ArtifactSource<'_>,
    origins: &OriginIndex<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<SymbolIndex<'a>, E> {
    let artifacts = k.canonical_keys(&resource.artifacts, |artifact| &artifact.path)?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    paths
        .try_reserve_exact(resource.artifacts.len())
        .map_err(|_| E::Limit)?;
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
            if !origins.contains_key(origin) {
                return Err(E::MissingReference);
            }
        }
    }
    let count = resource.symbol_bindings.len();
    k.admit_items(count as u64)?;
    let mut keys = Vec::<Vec<u8>>::new();
    let mut order = Vec::new();
    keys.try_reserve_exact(count).map_err(|_| E::Limit)?;
    order.try_reserve_exact(count).map_err(|_| E::Limit)?;
    for (index, binding) in resource.symbol_bindings.iter().enumerate() {
        let key = symbol_key(&binding.target, k)?;
        if let Some(previous) = keys.last() {
            let order = k.compare_bytes(previous, &key)?;
            if order.is_eq() {
                return Err(E::DuplicateKey);
            }
            if order.is_gt() {
                return Err(E::Encoding);
            }
        }
        keys.push(key);
        order.push(index);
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
        let key = k.key(&binding.target.artifact)?;
        let artifact = artifacts.find(&key, k)?.ok_or(E::SymbolMismatch)?;
        if !matches!(
            artifact.kind,
            ArtifactKind::TargetSource | ArtifactKind::Header
        ) || !origins.contains_key(&binding.origin)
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
        let key = k.key(&mapping.artifact)?;
        let artifact = artifacts.find(&key, k)?.ok_or(E::SymbolMismatch)?;
        if !k.equal(&artifact.content, &mapping.artifact_content)?
            || mapping.generated.start > mapping.generated.end
            || mapping.generated.end > artifact.bytes
            || mapping.origins.is_empty()
        {
            return Err(E::SymbolMismatch);
        }
        for origin in &mapping.origins {
            k.unit()?;
            if !origins.contains_key(origin) {
                return Err(E::MissingReference);
            }
            if !k.contains(&artifact.origin_ids, origin)? {
                return Err(E::SymbolMismatch);
            }
        }
    }
    Ok(OrderedKeys::new(&resource.symbol_bindings, keys, order))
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
fn symbol_key(target: &EmittedSymbol, k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
    super::super::super::wire::codec::wire_write::encode_record(
        &[
            ("artifact", &target.artifact),
            ("module", &target.module),
            ("name", &target.name),
        ],
        k.bytes,
        k.work,
    )
}
pub(in crate::semantic::target_resource) fn symbol<'a>(
    symbols: &SymbolIndex<'a>,
    target: &EmittedSymbol,
    k: &mut Kernel<'_, '_>,
) -> Result<(usize, &'a SymbolBindingV1), E> {
    let key = symbol_key(target, k)?;
    let index = symbols.find_index(&key, k)?.ok_or(E::SymbolMismatch)?;
    Ok((index, &symbols.values()[index]))
}
