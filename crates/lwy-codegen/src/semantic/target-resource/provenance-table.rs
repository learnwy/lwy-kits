//! Controlled origin entries, DAG and original/generated mapping laws.
use super::{kernel::Kernel, wire_stack::Stack, *};
use crate::semantic::request::{OriginTable, OriginTransform};
use TargetResourceReadErrorV1 as E;
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn table(table: &OriginTable, k: &mut Kernel<'_, '_>) -> Result<(), E> {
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
    for (index, entry) in table.entries.iter().enumerate() {
        if let Some(source) = &entry.source {
            for other in table.entries.iter().take(index) {
                k.unit()?;
                if let Some(other) = &other.source {
                    if k.equal(&source.file, &other.file)?
                        && !k.equal(&source.revision, &other.revision)?
                    {
                        return Err(E::GraphInvalid);
                    }
                }
            }
        }
    }
    Ok(())
}
