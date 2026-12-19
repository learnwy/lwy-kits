use crate::semantic::{
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn source(
    r: &TypeEmissionRequest,
    files: &mut [ArtifactFile],
    k: &mut Kernel<'_, '_>,
) -> Result<OriginTable, E> {
    let mut origins = k.copy(&r.origins)?;
    for file in files {
        k.unit()?;
        if file.kind != ArtifactKind::TargetSource {
            continue;
        }
        if file.origin_ids.is_empty() {
            k.admit_items(r.graph.nodes.len() as u64)?;
            file.origin_ids
                .try_reserve_exact(r.graph.nodes.len())
                .map_err(|_| E::Limit)?;
            for node in &r.graph.nodes {
                k.unit()?;
                let mut found = false;
                for id in &file.origin_ids {
                    k.unit()?;
                    found |= *id == node.origin;
                }
                if !found {
                    file.origin_ids.push(node.origin);
                }
            }
        }
        k.admit_items(1)?;
        origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
        origins.mappings.push(GeneratedMapping {
            artifact: k.copy(&file.path)?,
            artifact_content: k.copy(&file.content)?,
            generated: ByteRange {
                start: 0,
                end: file.bytes.len() as u64,
            },
            origins: k.copy(&file.origin_ids)?,
            role: MappingRole::Declaration,
        });
    }
    Ok(origins)
}
