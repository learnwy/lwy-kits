//! Compose actual C++ writer files before the one final resource assembly.
use crate::semantic::{
    request::*,
    symbol::*,
    target_resource::{
        ComposedBindingArtifact, OwnedTargetTypesCandidateV1, TargetResourceReadErrorV1 as E,
        wire::closed_wire::Kernel,
    },
    target_types::*,
};
fn file(
    input: &ArtifactFile,
    bytes: Option<Vec<u8>>,
    k: &mut Kernel<'_, '_>,
) -> Result<ArtifactFile, E> {
    let changed = bytes.is_some();
    let bytes = if let Some(bytes) = bytes {
        bytes
    } else {
        let mut output = k.buffer(input.bytes.len() as u64)?;
        k.append(&mut output, &input.bytes)?;
        k.finish(output)?
    };
    let content = if changed {
        k.digest(&bytes)?
    } else {
        k.copy(&input.content)?
    };
    Ok(ArtifactFile {
        path: k.copy(&input.path)?,
        kind: input.kind,
        bytes,
        content,
        media_type: k.copy(&input.media_type)?,
        origin_ids: k.copy(&input.origin_ids)?,
    })
}
pub(in crate::semantic::render::cpp) fn compose(
    original: &TargetTypesV1,
    source: &ArtifactFile,
    mappings: &[GeneratedMapping],
    binding: Option<ComposedBindingArtifact>,
    request: &TypeEmissionRequest,
    k: &mut Kernel<'_, '_>,
) -> Result<OwnedTargetTypesCandidateV1, E> {
    let digest = k.digest(&source.bytes)?;
    if source.path != "include/lwy-generated/source.hpp"
        || source.kind != ArtifactKind::TargetSource
        || source.bytes.is_empty()
        || std::str::from_utf8(&source.bytes).is_err()
        || !k.equal(&source.content, &digest)?
    {
        return Err(E::Integrity);
    }
    let extra = 1 + usize::from(binding.is_some());
    if original.rendered.files.len() as u64 + extra as u64
        > u64::from(request.limits.artifact_files)
    {
        return Err(E::Limit);
    }
    for id in &source.origin_ids {
        k.unit()?;
        if k.find(&request.origins.entries, id, |o| &o.id)?.is_none() {
            return Err(E::MissingReference);
        }
    }
    if let Some(binding) = binding.as_ref().map(ComposedBindingArtifact::file) {
        k.path(&binding.path)?;
        let content = k.digest(&binding.bytes)?;
        if binding.path == source.path
            || binding.kind != ArtifactKind::Resource
            || binding.media_type != "application/vnd.lwy.target-binding-plan+json"
            || binding.bytes.is_empty()
            || !k.equal(&content, &binding.content)?
        {
            return Err(E::Integrity);
        }
        for id in &binding.origin_ids {
            if k.find(&request.origins.entries, id, |o| &o.id)?.is_none() {
                return Err(E::MissingReference);
            }
        }
    }
    let mut origins = k.copy(&original.rendered.origins)?;
    k.admit_items(mappings.len() as u64)?;
    origins
        .mappings
        .try_reserve_exact(mappings.len())
        .map_err(|_| E::Limit)?;
    for mapping in mappings {
        k.unit()?;
        if mapping.artifact != source.path
            || !k.equal(&mapping.artifact_content, &source.content)?
            || mapping.generated.start >= mapping.generated.end
            || mapping.generated.end > source.bytes.len() as u64
            || mapping.origins.is_empty()
            || !matches!(
                mapping.role,
                MappingRole::Declaration | MappingRole::GeneratedGlue
            )
        {
            return Err(E::ProjectionMismatch);
        }
        for boundary in [mapping.generated.start, mapping.generated.end] {
            k.unit()?;
            if source
                .bytes
                .get(boundary as usize)
                .is_some_and(|b| b & 0xc0 == 0x80)
            {
                return Err(E::Integrity);
            }
        }
        for id in &mapping.origins {
            if !k.contains(&source.origin_ids, id)? {
                return Err(E::MissingReference);
            }
        }
        origins.mappings.push(k.copy(mapping)?);
    }
    let mut origin_bytes = Some(k.key(&origins)?);
    let mut files = Vec::new();
    k.admit_items(original.rendered.files.len() as u64 + extra as u64)?;
    files
        .try_reserve_exact(original.rendered.files.len() + extra)
        .map_err(|_| E::Limit)?;
    let mut total = source.bytes.len() as u64;
    if let Some(binding) = binding.as_ref().map(ComposedBindingArtifact::file) {
        total = total
            .checked_add(binding.bytes.len() as u64)
            .ok_or(E::Limit)?;
    }
    if total > request.limits.artifact_bytes {
        return Err(E::Limit);
    }
    for input in &original.rendered.files {
        k.unit()?;
        if input.path == source.path
            || binding
                .as_ref()
                .is_some_and(|b| b.file().path == input.path)
        {
            return Err(E::DuplicateKey);
        }
        let replacement = if input.path == "origins.json" {
            if input.kind != ArtifactKind::OriginMap {
                return Err(E::Integrity);
            }
            Some(origin_bytes.take().ok_or(E::Integrity)?)
        } else {
            None
        };
        let copied = file(input, replacement, k)?;
        total = total
            .checked_add(copied.bytes.len() as u64)
            .ok_or(E::Limit)?;
        if total > request.limits.artifact_bytes {
            return Err(E::Limit);
        }
        files.push(copied);
    }
    if origin_bytes.is_some() {
        return Err(E::MissingReference);
    }
    files.push(file(source, None, k)?);
    let rendered = RenderedTypes {
        files,
        symbols: k.copy(&original.rendered.symbols)?,
        alias_symbols: k.copy(&original.rendered.alias_symbols)?,
        helper_requirements: k.copy(&original.rendered.helper_requirements)?,
        origins,
    };
    OwnedTargetTypesCandidateV1::materialize(rendered, &original.api, binding, k)
}
