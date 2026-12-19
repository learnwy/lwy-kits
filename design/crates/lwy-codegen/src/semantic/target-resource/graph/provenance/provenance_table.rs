//! Controlled origin entries, DAG and original/generated mapping laws.
use super::super::super::{kernel::Kernel, wire::codec::wire_stack::Stack, *};
use crate::semantic::{
    graph::OriginId,
    request::{OriginEntry, OriginTable, OriginTransform},
};
use TargetResourceReadErrorV1 as E;
use std::collections::{BTreeMap, BTreeSet};
pub(in crate::semantic::target_resource) type OriginIndex<'a> = BTreeMap<OriginId, &'a OriginEntry>;

pub(in crate::semantic::target_resource) fn table(
    table: &OriginTable,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    indexed_table(table, k).map(drop)
}

pub(in crate::semantic::target_resource) fn indexed_table<'a>(
    table: &'a OriginTable,
    k: &mut Kernel<'_, '_>,
) -> Result<OriginIndex<'a>, E> {
    if table.schema != "lwy.origins" || table.major != 1 || table.minor != 0 {
        return Err(E::GraphInvalid);
    }
    let mut index = BTreeMap::new();
    for entry in &table.entries {
        k.unit()?;
        if index.insert(entry.id, entry).is_some() {
            return Err(E::DuplicateKey);
        }
        if let Some(source) = &entry.source {
            if source.range.start > source.range.end {
                return Err(E::GraphInvalid);
            }
            k.path(&source.file.path).map_err(|error| {
                if error == E::Limit {
                    error
                } else {
                    E::GraphInvalid
                }
            })?;
        }
    }
    for entry in &table.entries {
        k.unit()?;
        if (entry.transform == OriginTransform::Source && entry.source.is_none())
            || (entry.transform == OriginTransform::Helper && entry.helper.is_none())
        {
            return Err(E::GraphInvalid);
        }
        let mut parents = BTreeSet::new();
        for parent in &entry.parents {
            k.unit()?;
            if !parents.insert(*parent) {
                return Err(E::GraphInvalid);
            }
        }
    }
    for entry in &table.entries {
        k.unit()?;
        let mut pending = Stack::new();
        let mut seen = BTreeSet::new();
        for parent in &entry.parents {
            k.unit()?;
            pending.push(*parent);
        }
        while let Some(id) = pending.pop() {
            k.unit()?;
            if id == entry.id {
                return Err(E::GraphInvalid);
            }
            if !seen.insert(id) {
                continue;
            }
            let parent = index.get(&id).ok_or(E::MissingReference)?;
            for parent in &parent.parents {
                k.unit()?;
                pending.push(*parent);
            }
        }
    }
    for mapping in &table.mappings {
        k.unit()?;
        k.path(&mapping.artifact).map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::GraphInvalid
            }
        })?;
        if mapping.artifact_content.0.len() != 64
            || mapping.generated.start > mapping.generated.end
            || mapping.origins.is_empty()
        {
            return Err(E::GraphInvalid);
        }
        for byte in mapping.artifact_content.0.bytes() {
            k.unit()?;
            if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
                return Err(E::GraphInvalid);
            }
        }
        for origin in &mapping.origins {
            k.unit()?;
            if !index.contains_key(origin) {
                return Err(E::MissingReference);
            }
        }
    }
    revisions(table, k)?;
    Ok(index)
}
fn revisions(table: &OriginTable, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    // File identity includes the complete package instance and exact path.
    // Compare each later revision with the first one for that same file, rather
    // than re-encoding every pair of ranges. Keys and slots live only in this pass.
    k.admit_items(table.entries.len() as u64)?;
    let mut files: Vec<(Vec<u8>, &crate::semantic::request::SourceRevision)> = Vec::new();
    files
        .try_reserve_exact(table.entries.len())
        .map_err(|_| E::Limit)?;
    for entry in &table.entries {
        k.unit()?;
        let Some(source) = &entry.source else {
            continue;
        };
        let key = k.key(&source.file)?;
        let mut low = 0;
        let mut high = files.len();
        let mut found = false;
        while low < high {
            k.unit()?;
            let middle = low + (high - low) / 2;
            match k.compare_bytes(&files[middle].0, &key)? {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => {
                    if !k.equal(&source.revision, files[middle].1)? {
                        return Err(E::GraphInvalid);
                    }
                    found = true;
                    break;
                }
            }
        }
        if found {
            continue;
        }
        // The pre-reserved vector cannot reallocate. Admit and debit each moved
        // slot before insertion; a stop never performs the pending move.
        k.admit_items((files.len() - low) as u64)?;
        for _ in low..files.len() {
            k.unit()?;
        }
        files.insert(low, (key, &source.revision));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
