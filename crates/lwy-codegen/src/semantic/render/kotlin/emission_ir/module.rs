//! Compose real module bytes with this actual type emission before final resource preparation.
use super::*;
use crate::semantic::{
    symbol::{ArtifactFile, ArtifactKind, RenderedTypes},
    target_resource::wire::closed_wire::Kernel,
};
fn file(value: &ArtifactFile, k: &mut Kernel<'_, '_>) -> Result<ArtifactFile, E> {
    k.path(&value.path)?;
    let content = k.digest(&value.bytes).map_err(|_| E::Limit)?;
    if !k.equal(&content, &value.content)? {
        return Err(E::Integrity);
    }
    let mut bytes = k.buffer(value.bytes.len() as u64).map_err(|_| E::Limit)?;
    k.append(&mut bytes, &value.bytes).map_err(|_| E::Limit)?;
    Ok(ArtifactFile {
        path: k.copy(&value.path)?,
        kind: value.kind,
        bytes: k.finish(bytes).map_err(|_| E::Limit)?,
        content,
        media_type: k.copy(&value.media_type)?,
        origin_ids: k.copy(&value.origin_ids)?,
    })
}
impl KotlinTargetEmissionV1<'_> {
    /// Borrow the exact package used by this actual emitter on its original attempt.
    pub fn package_with_work(
        &self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&NativePackageRef, SourceTypeRenderErrorV1> {
        self.draft_types(work)?;
        Ok(&self.package)
    }

    /// Compose the actual module/source-map candidate and original canonical plan artifact.
    /// This records bytes, not body semantics or Source/runtime authority. The owning typed
    /// body producer must supply its actual private draft and re-prepare Source retention
    /// against the resulting final assembly before private generated-body finalization.
    pub fn assemble_with_source_module_v1(
        &self,
        module: &ArtifactFile,
        entries: &[OriginEntry],
        mappings: &[GeneratedMapping],
        plan: &ArtifactFile,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
        self.draft_types(work)?;
        work.with_wire(
            self.request,
            |k| {
                if module.kind != ArtifactKind::TargetSource || plan.kind != ArtifactKind::Resource
                {
                    return Err(E::RequestMismatch);
                }
                k.path(&module.path)?;
                k.path(&plan.path)?;
                if k.equal(&module.path, &plan.path)? {
                    return Err(E::DuplicateKey);
                }
                let mut origins = k.copy(&self.types.rendered.origins)?;
                for entry in entries {
                    k.unit()?;
                    if k.find(&origins.entries, &entry.id, |e| &e.id)?.is_some() {
                        return Err(E::DuplicateKey);
                    }
                    k.admit_items(1)?;
                    origins.entries.try_reserve(1).map_err(|_| E::Limit)?;
                    origins.entries.push(k.copy(entry)?);
                }
                for mapping in mappings {
                    k.unit()?;
                    if !k.equal(&mapping.artifact, &module.path)?
                        || !k.equal(&mapping.artifact_content, &module.content)?
                        || mapping.generated.start > mapping.generated.end
                        || mapping.generated.end > module.bytes.len() as u64
                    {
                        return Err(E::ProjectionMismatch);
                    }
                    k.admit_items(1)?;
                    origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
                    origins.mappings.push(k.copy(mapping)?);
                }
                let count = self
                    .types
                    .rendered
                    .files
                    .len()
                    .checked_add(2)
                    .ok_or(E::Limit)?;
                if count as u64 > u64::from(self.request.limits.artifact_files) {
                    return Err(E::Limit);
                }
                k.admit_items(count as u64)?;
                let mut files = Vec::new();
                files.try_reserve_exact(count).map_err(|_| E::Limit)?;
                let mut origin_map = false;
                let mut bytes = 0u64;
                for original in &self.types.rendered.files {
                    k.unit()?;
                    if k.equal(&original.path, &module.path)?
                        || k.equal(&original.path, &plan.path)?
                    {
                        return Err(E::DuplicateKey);
                    }
                    let next = if k
                        .compare_bytes(original.path.as_bytes(), b"origins.json")?
                        .is_eq()
                    {
                        if origin_map {
                            return Err(E::DuplicateKey);
                        }
                        origin_map = true;
                        let encoded = k.key(&origins)?;
                        ArtifactFile {
                            path: k.copy(&original.path)?,
                            kind: original.kind,
                            content: k.digest(&encoded).map_err(|_| E::Limit)?,
                            bytes: encoded,
                            media_type: k.copy(&original.media_type)?,
                            origin_ids: k.copy(&original.origin_ids)?,
                        }
                    } else {
                        file(original, k)?
                    };
                    bytes = bytes.checked_add(next.bytes.len() as u64).ok_or(E::Limit)?;
                    files.push(next);
                }
                if !origin_map {
                    return Err(E::MissingReference);
                }
                for source in [module, plan] {
                    k.unit()?;
                    let next = file(source, k)?;
                    bytes = bytes.checked_add(next.bytes.len() as u64).ok_or(E::Limit)?;
                    if bytes > self.request.limits.artifact_bytes {
                        return Err(E::Limit);
                    }
                    files.push(next);
                }
                Ok(TargetTypesV1 {
                    api: k.copy(&self.types.api)?,
                    rendered: RenderedTypes {
                        files,
                        origins,
                        symbols: k.copy(&self.types.rendered.symbols)?,
                        alias_symbols: k.copy(&self.types.rendered.alias_symbols)?,
                        helper_requirements: k.copy(&self.types.rendered.helper_requirements)?,
                    },
                })
            },
            driver::wire_error,
        )
    }
}
