//! Same-module declaration fragments share one actual file and content identity.
use super::*;
use crate::semantic::graph::Digest;
#[cfg(test)]
mod tests;

pub(in crate::semantic::render::typescript::package) struct HeaderPlacement {
    pub offset: u64,
    pub content: Digest,
}

pub(in crate::semantic::render::typescript::package) fn append_header<'r>(
    output: &mut TypeDraft,
    fragment: ArtifactFile,
    owner: &mut impl EmissionWork<'r>,
) -> Result<HeaderPlacement, SourceTypeRenderErrorV1> {
    if fragment.kind != ArtifactKind::Header {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let request = owner.request();
    let destination = super::paths::destination(
        output,
        &fragment,
        super::paths::Destination::HeaderFragment,
        owner,
    )?;
    let Some(index) = destination else {
        let content = owner.with_wire(request, |k| k.copy(&fragment.content), rejected)?;
        append(&mut output.write().rendered.files, [fragment], 1, owner)?;
        return Ok(HeaderPlacement { offset: 0, content });
    };
    let previous = &output.read().rendered.files[index];
    let offset = previous.bytes.len() as u64;
    let Some(length) = offset.checked_add(fragment.bytes.len() as u64) else {
        return owner.reject(rejected(E::Limit));
    };
    let mut buffer = owner.buffer(length)?;
    owner.append(&mut buffer, &previous.bytes)?;
    owner.append(&mut buffer, &fragment.bytes)?;
    let bytes = owner.finish(buffer)?;
    let content = owner.digest(&bytes)?;
    let count = previous
        .origin_ids
        .len()
        .checked_add(fragment.origin_ids.len())
        .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    let mut origins = reserve(count, owner)?;
    for origin in previous.origin_ids.iter().chain(&fragment.origin_ids) {
        owner.unit()?;
        let mut present = false;
        for prior in &origins {
            owner.unit()?;
            present |= prior == origin;
        }
        if !present {
            origins.push(*origin);
        }
    }
    let types = output.write();
    for mapping in &mut types.rendered.origins.mappings {
        owner.unit()?;
        if owner
            .compare_bytes(mapping.artifact.as_bytes(), fragment.path.as_bytes())?
            .is_eq()
        {
            mapping.artifact_content = owner.with_wire(request, |k| k.copy(&content), rejected)?;
        }
    }
    let file = &mut types.rendered.files[index];
    file.bytes = bytes;
    file.content = owner.with_wire(request, |k| k.copy(&content), rejected)?;
    file.origin_ids = origins;
    owner.poll()?;
    Ok(HeaderPlacement { offset, content })
}
