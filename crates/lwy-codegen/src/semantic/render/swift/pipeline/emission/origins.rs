//! Bind every indexed declaration and unindexed owner fragment to actual source bytes.
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{SymbolBindingV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
pub(super) fn source(
    request: &TypeEmissionRequest,
    source_path: &str,
    content: &Digest,
    spans: &[SymbolBindingV1],
    fragments: Vec<(OriginId, u64, u64, MappingRole)>,
    k: &mut Kernel<'_, '_>,
) -> Result<(OriginTable, Vec<OriginId>), E> {
    let mut origins = k.copy(&request.origins)?;
    let mapping_count = spans.len().checked_add(fragments.len()).ok_or(E::Limit)?;
    k.admit_items(mapping_count as u64)?;
    origins
        .mappings
        .try_reserve_exact(mapping_count)
        .map_err(|_| E::Limit)?;
    let mut origin_ids = Vec::new();
    origin_ids
        .try_reserve_exact(mapping_count)
        .map_err(|_| E::Limit)?;
    for span in spans {
        k.unit()?;
        let mut present = false;
        for old in &origin_ids {
            k.unit()?;
            present |= *old == span.origin;
        }
        if !present {
            origin_ids.push(span.origin);
        }
        origins.mappings.push(GeneratedMapping {
            artifact: super::super::text::string(k, |out, k| out.push(source_path, k))?,
            artifact_content: k.copy(content)?,
            generated: ByteRange {
                start: span.declaration_start,
                end: span.declaration_end,
            },
            origins: vec![span.origin],
            role: MappingRole::Declaration,
        });
    }
    for (origin, start, end, role) in fragments {
        k.unit()?;
        let mut present = false;
        for old in &origin_ids {
            k.unit()?;
            present |= *old == origin;
        }
        if !present {
            origin_ids.push(origin);
        }
        origins.mappings.push(GeneratedMapping {
            artifact: super::super::text::string(k, |out, k| out.push(source_path, k))?,
            artifact_content: k.copy(content)?,
            generated: ByteRange { start, end },
            origins: vec![origin],
            role,
        });
    }
    Ok((origins, origin_ids))
}
