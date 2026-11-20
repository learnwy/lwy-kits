//! Public in-memory Range companion production and independent structural reading.
use super::super::super::{
    kernel::Kernel, wire::codec::wire_parse, wire::codec::wire_read::Reader,
    wire::codec::wire_write, *,
};
use super::admit::Continue;
use crate::semantic::{range_protocol::*, render_control::*, request::RenderLimits, symbol::*};
use TargetResourceReadErrorV1 as E;
const MEDIA: &str = "application/vnd.lwy.range.module+json";
/// Encode the shared accepted companion independently of any particular target renderer.
pub fn range_module_artifact_v1(
    api: &RangeModuleApiV1,
    path: &str,
    limits: &RenderLimits,
) -> Result<ArtifactFile, E> {
    let probe = Continue;
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
        limits.steps,
    )
    .map_err(|_| E::Limit)?;
    artifact(api, path, limits.artifact_bytes, &mut work)
}
/// Encode and hash the exact shared Range companion under the caller's live meter.
/// Encoding and hashing both use the original probe and request's total ceiling.
pub fn range_module_artifact_with_work_v1(
    api: &RangeModuleApiV1,
    path: &str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
    let request = owner.request;
    owner.check(request, None)?;
    match artifact(
        api,
        path,
        owner.request.limits.artifact_bytes,
        &mut owner.work,
    ) {
        Ok(artifact) => Ok(artifact),
        Err(error) => owner.work.reject(super::source::mapped(error)),
    }
}
fn artifact(
    api: &RangeModuleApiV1,
    path: &str,
    byte_limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<ArtifactFile, E> {
    let mut k = Kernel {
        work,
        bytes: byte_limit,
    };
    k.path(path)?;
    let bytes = wire_write::encode(api, k.bytes, k.work)?;
    let content = render_digest_v1(&bytes, k.work).map_err(|_| E::Limit)?;
    let length = path.len() as u64;
    let mut owned_path = RenderBufferV1::new(length, length, k.work).map_err(|_| E::Limit)?;
    owned_path
        .append(path.as_bytes(), length, k.work)
        .map_err(|_| E::Limit)?;
    let owned_path = owned_path.finish(k.work).map_err(|_| E::Limit)?;
    // SAFETY: the complete borrowed str was copied byte-for-byte into this
    // private buffer. No mutation or alternate input can enter its UTF-8 bytes.
    let owned_path = unsafe { String::from_utf8_unchecked(owned_path) };
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(ArtifactFile {
        path: owned_path,
        kind: ArtifactKind::Resource,
        bytes,
        content,
        media_type: MEDIA.into(),
        origin_ids: vec![],
    })
}
/// Validate and read the additive lwy.range.module.v1 companion from actual artifacts.
/// This does not reconstruct its original Range validation or factory authority.
pub fn range_module_api_v1(rendered: &RenderedTypes) -> Result<RangeModuleApiV1, E> {
    let mut selected = None;
    let mut byte_limit = 0u64;
    for file in &rendered.files {
        byte_limit = byte_limit
            .checked_add(file.bytes.len() as u64)
            .ok_or(E::Limit)?;
        if file.media_type == MEDIA {
            if selected.is_some() {
                return Err(E::RangeMismatch);
            }
            selected = Some(file);
        }
    }
    let file = selected.ok_or(E::RangeMismatch)?;
    let probe = Continue;
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
        u64::MAX,
    )
    .map_err(|_| E::Limit)?;
    let mut k = Kernel {
        work: &mut work,
        bytes: byte_limit,
    };
    k.path(&file.path).map_err(|_| E::RangeMismatch)?;
    let digest = render_digest_v1(&file.bytes, k.work).map_err(|_| E::Limit)?;
    if !k.equal(&digest, &file.content)? {
        return Err(E::RangeMismatch);
    }
    let document = wire_parse::parse(&file.bytes, k.work).map_err(|_| E::RangeMismatch)?;
    let api = Reader::new(document, k.work)?
        .decode::<RangeModuleApiV1>()
        .map_err(|_| E::RangeMismatch)?;
    let mut previous = None;
    for range in &api.ranges {
        k.unit()?;
        if previous.is_some_and(|old| old >= range.range) {
            return Err(E::RangeMismatch);
        }
        previous = Some(range.range);
        for (index, operation) in range.operations.iter().enumerate() {
            k.unit()?;
            if operation.role.is_codec() != operation.codec_identity.is_some() {
                return Err(E::RangeMismatch);
            }
            for old in range.operations.iter().take(index) {
                if old.role == operation.role
                    && k.equal(&old.codec_identity, &operation.codec_identity)?
                {
                    return Err(E::RangeMismatch);
                }
            }
            if let Some(identity) = &operation.codec_identity {
                if identity.profile != crate::semantic::graph::CodecProfile::PortableJsonV1 {
                    return Err(E::RangeMismatch);
                }
            }
            let mut artifact = None;
            for file in &rendered.files {
                if k.equal(&file.path, &operation.target.artifact)? {
                    artifact = Some(file);
                    break;
                }
            }
            let artifact = artifact.ok_or(E::RangeMismatch)?;
            k.path(&artifact.path).map_err(|_| E::RangeMismatch)?;
            let digest = render_digest_v1(&artifact.bytes, k.work).map_err(|_| E::Limit)?;
            if !k.equal(&digest, &artifact.content)? {
                return Err(E::RangeMismatch);
            }
            if !matches!(
                artifact.kind,
                ArtifactKind::Header | ArtifactKind::TargetSource
            ) || operation.target.module.is_empty()
            {
                return Err(E::RangeMismatch);
            }
            k.ident(&operation.target.name)
                .map_err(|_| E::RangeMismatch)?;
            for module in &operation.target.module {
                k.ident(module).map_err(|_| E::RangeMismatch)?;
            }
            for requirement in &operation.helper_requirements {
                let mut found = false;
                for selected in &rendered.helper_requirements {
                    if k.equal(requirement, selected)? {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Err(E::RangeMismatch);
                }
            }
        }
        for role in [
            RangeOperationRoleV1::Equal,
            RangeOperationRoleV1::HashContribution,
            RangeOperationRoleV1::Debug,
        ] {
            if !range
                .operations
                .iter()
                .any(|operation| operation.role == role)
            {
                return Err(E::RangeMismatch);
            }
        }
        for operation in &range.operations {
            if let Some(identity) = &operation.codec_identity {
                for role in [
                    RangeOperationRoleV1::CodecDerive,
                    RangeOperationRoleV1::CodecToJson,
                    RangeOperationRoleV1::CodecFromJson,
                ] {
                    let mut found = false;
                    for candidate in &range.operations {
                        if candidate.role == role {
                            if let Some(selected) = &candidate.codec_identity {
                                if k.equal(selected, identity)? {
                                    found = true;
                                    break;
                                }
                            }
                        }
                    }
                    if !found {
                        return Err(E::RangeMismatch);
                    }
                }
            }
        }
    }
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(api)
}
