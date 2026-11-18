//! Artifact identity and generated-range assembly.
use crate::semantic::render::c::{context::*, names, output::Ledger};
use crate::semantic::{request::*, symbol::*, validate::*};
use std::collections::BTreeSet;
pub(in crate::semantic::render::c) fn assemble(
    valid: &ValidatedRequest<'_>,
    mut rendered: RenderedTypes,
    files: Vec<(String, ArtifactKind, String)>,
    ledger: &mut Ledger<'_>,
) -> Result<RenderedTypes, RenderRejected> {
    let r = valid.request();
    if files.len() > r.limits.artifact_files as usize {
        return Err(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
    }
    let mut paths = BTreeSet::new();
    let ids: Vec<_> = r.origins.entries.iter().map(|e| e.id).collect();
    rendered.origins.mappings.clear();
    for (path, kind, source) in files {
        ledger.charge(source.len())?;
        if !crate::semantic::validate::valid_artifact_path(&path)
            || !paths.insert(path.to_ascii_lowercase())
        {
            return Err(failure(
                RenderRejectCode::NameCollision,
                ValidationIssue::Symbol,
            ));
        }
        let content = names::digest(source.as_bytes());
        if matches!(kind, ArtifactKind::Header | ArtifactKind::TargetSource) {
            rendered.origins.mappings.push(GeneratedMapping {
                artifact: path.clone(),
                artifact_content: content.clone(),
                generated: ByteRange {
                    start: 0,
                    end: source.len() as u64,
                },
                origins: ids.clone(),
                role: MappingRole::GeneratedGlue,
            });
        }
        rendered.files.push(ArtifactFile {
            path,
            kind,
            bytes: source.into_bytes(),
            content,
            media_type: if kind == ArtifactKind::Manifest {
                "application/json"
            } else {
                "text/x-c; charset=utf-8"
            }
            .into(),
            origin_ids: ids.clone(),
        });
    }
    if rendered
        .symbols
        .iter()
        .any(|s| !rendered.files.iter().any(|f| f.path == s.target.artifact))
        || rendered
            .alias_symbols
            .iter()
            .any(|s| !rendered.files.iter().any(|f| f.path == s.emitted.artifact))
    {
        return Err(mismatch(ValidationIssue::Symbol));
    }
    valid.validate_helper_requirements(&rendered.helper_requirements)?;
    Ok(rendered)
}
