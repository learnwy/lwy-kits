//! One actual file may contain several distinct public factory declarations.
use super::super::super::{artifacts, generated_completion::FactoryEmission};
use crate::semantic::render::typescript::package::assembly::collect;
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    graph::OriginId,
    render_control::SourceTypeRenderErrorV1,
    request::ByteRange,
    symbol::ArtifactFile,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
};

pub(in crate::semantic::render::typescript::package) fn collect(
    factories: &mut [FactoryEmission<'_>],
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for index in 0..factories.len() {
        owner.unit()?;
        let mut earlier = false;
        for previous in &factories[..index] {
            owner.unit()?;
            earlier |= owner
                .compare_bytes(
                    previous.actual.file.path.as_bytes(),
                    factories[index].actual.file.path.as_bytes(),
                )?
                .is_eq();
        }
        if earlier {
            continue;
        }
        let path = &factories[index].actual.file.path;
        let mut members = reserve(factories.len(), owner)?;
        let mut length = 0u64;
        for (position, factory) in factories.iter().enumerate().skip(index) {
            owner.unit()?;
            if owner
                .compare_bytes(path.as_bytes(), factory.actual.file.path.as_bytes())?
                .is_eq()
            {
                members.push(position);
                let Some(next) = length.checked_add(factory.actual.file.bytes.len() as u64) else {
                    return owner.reject(rejected(E::Limit));
                };
                length = next;
            }
        }
        let mut buffer = owner.buffer(length)?;
        for position in &members {
            owner.unit()?;
            owner.append(&mut buffer, &factories[*position].actual.file.bytes)?;
        }
        let bytes = owner.finish(buffer)?;
        let content = owner.digest(&bytes)?;
        let first = &factories[index].actual.file;
        let request = owner.request();
        let (path, media_type, kind) = owner.with_wire(
            request,
            |k| Ok((k.copy(&first.path)?, k.copy(&first.media_type)?, first.kind)),
            rejected,
        )?;
        let mut origins = reserve(factories.len(), owner)?;
        for position in &members {
            for origin in &factories[*position].actual.file.origin_ids {
                insert_origin(*origin, &mut origins, owner)?;
            }
        }
        let file = ArtifactFile {
            path,
            bytes,
            content,
            kind,
            media_type,
            origin_ids: origins,
        };
        let mut offset = 0u64;
        for position in members {
            owner.unit()?;
            let actual = &mut factories[position].actual;
            let fragment_bytes = actual.file.bytes.len() as u64;
            shift(&mut actual.declaration.span, offset, owner)?;
            for call in &mut actual.private_hash_calls {
                owner.unit()?;
                shift(call.span_mut(), offset, owner)?;
            }
            if let Some(import) = &mut actual.codec_import {
                shift(import, offset, owner)?;
            }
            for entry in &mut actual.entries {
                owner.unit()?;
                for call in &mut entry.codec_calls {
                    shift(&mut call.span, offset, owner)?;
                }
                shift(&mut entry.compiler_span, offset, owner)?;
                shift(&mut entry.implementation.span, offset, owner)?;
                if let Some(hash) = &mut entry.private_hash {
                    shift(&mut hash.registration_span, offset, owner)?;
                    for consumer in &mut hash.consumers {
                        shift(&mut consumer.span, offset, owner)?;
                    }
                }
            }
            for mapping in &mut actual.mappings {
                owner.unit()?;
                shift(&mut mapping.generated, offset, owner)?;
                mapping.artifact_content =
                    owner.with_wire(request, |k| k.copy(&file.content), rejected)?;
            }
            for binding in &mut actual.bindings {
                owner.unit()?;
                let mut span = ByteRange {
                    start: binding.declaration_start,
                    end: binding.declaration_end,
                };
                shift(&mut span, offset, owner)?;
                binding.declaration_start = span.start;
                binding.declaration_end = span.end;
            }
            let mappings = owner.with_wire(request, |k| k.copy(&actual.mappings), rejected)?;
            let count = mappings.len();
            collect::append(
                &mut draft.parts().0.rendered.origins.mappings,
                mappings,
                count,
                owner,
            )?;
            actual.file = artifacts::copy_artifact(&file, owner)?;
            let Some(next) = offset.checked_add(fragment_bytes) else {
                return owner.reject(rejected(E::Limit));
            };
            offset = next;
        }
        let origin = factories[index].actual.declaration.origin;
        collect::artifact(draft, file, origin, owner)?;
    }
    Ok(())
}
fn insert_origin(
    origin: OriginId,
    target: &mut Vec<OriginId>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let mut present = false;
    for value in target.iter() {
        owner.unit()?;
        present |= *value == origin;
    }
    if !present {
        collect::append(target, [origin], 1, owner)?;
    }
    Ok(())
}
fn shift(
    span: &mut ByteRange,
    offset: u64,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    owner.unit()?;
    let (Some(start), Some(end)) = (span.start.checked_add(offset), span.end.checked_add(offset))
    else {
        return owner.reject(rejected(E::Limit));
    };
    span.start = start;
    span.end = end;
    Ok(())
}
