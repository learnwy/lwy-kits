//! Actual finite artifact bytes are copied and hashed on the original work owner.
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    symbol::ArtifactFile,
    target_binding_plan::PreparedTargetBindingV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1},
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
fn rejected(error: TargetResourceReadErrorV1) -> RenderRejected {
    RenderRejected {
        code: if error == TargetResourceReadErrorV1::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn copy_artifact(
    artifact: &ArtifactFile,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
    let mut buffer = owner.buffer(artifact.bytes.len() as u64)?;
    owner.append(&mut buffer, &artifact.bytes)?;
    let bytes = owner.finish(buffer)?;
    let content = owner.digest(&bytes)?;
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            k.path(&artifact.path)?;
            if !k.equal(&content, &artifact.content)? {
                return Err(TargetResourceReadErrorV1::Integrity);
            }
            Ok(ArtifactFile {
                path: k.copy(&artifact.path)?,
                kind: artifact.kind,
                bytes,
                content,
                media_type: k.copy(&artifact.media_type)?,
                origin_ids: k.copy(&artifact.origin_ids)?,
            })
        },
        rejected,
    )
}
/// S5 retains precisely the shared canonical plan and actual materialized helper
/// artifacts. No expected digest or second serializer manufactures those bytes.
pub(in crate::semantic::render::typescript) fn binding_resources(
    prepared: &PreparedTargetBindingV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<ArtifactFile>, SourceTypeRenderErrorV1> {
    let view = prepared.read_with_work(owner)?;
    let Some(capacity) = view.finite_helpers.len().checked_add(1) else {
        return owner.reject(rejected(TargetResourceReadErrorV1::Limit));
    };
    owner.admit_items(capacity as u64)?;
    if capacity as u64 > u64::from(owner.request().limits.artifact_files) {
        return owner.reject(rejected(TargetResourceReadErrorV1::Limit));
    }
    let mut files = Vec::new();
    if files.try_reserve_exact(capacity).is_err() {
        return owner.reject(rejected(TargetResourceReadErrorV1::Limit));
    }
    for helper in view.finite_helpers {
        owner.unit()?;
        files.push(copy_artifact(helper.artifact(), owner)?);
    }
    files.push(prepared.plan_artifact_with_work_v1(owner)?);
    owner.poll()?;
    Ok(files)
}
