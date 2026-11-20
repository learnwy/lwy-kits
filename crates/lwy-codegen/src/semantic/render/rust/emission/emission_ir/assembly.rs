//! Compose the actual Rust activation module with this original emission attempt.
use super::*;
use crate::semantic::{
    request::{GeneratedMapping, OriginEntry},
    symbol::{ArtifactFile, ArtifactKind, RenderedTypes},
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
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
/// Checked body writer's private setup fragments in the actual definitions artifact.
#[derive(Clone, Copy)]
pub struct RustSourceSetupV1<'a> {
    /// Replacement bytes for the definition type count.
    pub type_count: &'a [u8],
    /// Additional fields in the ordinary definitions struct.
    pub fields: &'a [u8],
    /// Declarations inserted before definition resolution.
    pub declare: &'a [u8],
    /// Resolution code for the additional definitions.
    pub resolve: &'a [u8],
    /// Initializers for the additional struct fields.
    pub init: &'a [u8],
}

fn install_setup(
    original: &ArtifactFile,
    setup: RustSourceSetupV1<'_>,
    origins: &mut crate::semantic::request::OriginTable,
    k: &mut Kernel<'_, '_>,
) -> Result<ArtifactFile, E> {
    let mut output = file(original, k)?;
    let source = std::str::from_utf8(&original.bytes).map_err(|_| E::Integrity)?;
    let mut positions = [(0usize, &[][..]); 5];
    for (slot, (marker, fragment)) in positions.iter_mut().zip([
        ("/*lwy:source-fields*/", setup.fields),
        ("/*lwy:source-type-count*/", setup.type_count),
        ("/*lwy:source-declare*/", setup.declare),
        ("/*lwy:source-resolve*/", setup.resolve),
        ("/*lwy:source-init*/", setup.init),
    ]) {
        k.admit_items(source.len() as u64)?;
        let mut found = source.match_indices(marker);
        let (offset, _) = found.next().ok_or(E::MissingReference)?;
        if found.next().is_some() {
            return Err(E::DuplicateKey);
        }
        *slot = (offset + marker.len(), fragment);
    }
    let size = positions
        .iter()
        .try_fold(original.bytes.len() as u64, |size, (_, fragment)| {
            size.checked_add(fragment.len() as u64)
        })
        .ok_or(E::Limit)?;
    let mut bytes = k.buffer(size).map_err(|_| E::Limit)?;
    let mut cursor = 0;
    for (offset, fragment) in positions {
        let prefix = original
            .bytes
            .get(cursor..offset)
            .ok_or(E::ProjectionMismatch)?;
        k.append(&mut bytes, prefix).map_err(|_| E::Limit)?;
        k.append(&mut bytes, fragment).map_err(|_| E::Limit)?;
        cursor = offset;
    }
    k.append(&mut bytes, &original.bytes[cursor..])
        .map_err(|_| E::Limit)?;
    output.bytes = k.finish(bytes).map_err(|_| E::Limit)?;
    output.content = k.digest(&output.bytes).map_err(|_| E::Limit)?;
    for mapping in &mut origins.mappings {
        if !k.equal(&mapping.artifact, &output.path)? {
            continue;
        }
        let start = mapping.generated.start;
        let end = mapping.generated.end;
        for (offset, fragment) in positions {
            if (offset as u64) <= start {
                mapping.generated.start = mapping
                    .generated
                    .start
                    .checked_add(fragment.len() as u64)
                    .ok_or(E::Limit)?;
            }
            if (offset as u64) < end {
                mapping.generated.end = mapping
                    .generated
                    .end
                    .checked_add(fragment.len() as u64)
                    .ok_or(E::Limit)?;
            }
        }
        mapping.artifact_content = k.copy(&output.content)?;
    }
    Ok(output)
}

impl RustTargetEmissionV1<'_> {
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
        setup: RustSourceSetupV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
        work.check_identity(&self.attempt)?;
        if !std::ptr::eq(self.request, work.request()) {
            return Err(rejected());
        }
        work.with_wire(
            self.request,
            |k| {
                if module.kind != ArtifactKind::TargetSource || plan.kind != ArtifactKind::Resource
                {
                    return Err(E::RequestMismatch);
                }
                k.path(&module.path)?;
                if !k
                    .compare_bytes(module.path.as_bytes(), b"src/source_activations.rs")?
                    .is_eq()
                {
                    return Err(E::RequestMismatch);
                }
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
                let mut origin_file = None;
                let mut bytes = 0u64;
                for original in &self.types.rendered.files {
                    k.unit()?;
                    if k.equal(&original.path, &module.path)?
                        || k.equal(&original.path, &plan.path)?
                    {
                        return Err(E::DuplicateKey);
                    }
                    let next = if k
                        .compare_bytes(original.path.as_bytes(), b"src/lib.rs")?
                        .is_eq()
                    {
                        let mut next = file(original, k)?;
                        let mut bytes = k
                            .buffer(next.bytes.len() as u64 + 64 + self.entry.len() as u64)
                            .map_err(|_| E::Limit)?;
                        k.append(&mut bytes, &next.bytes).map_err(|_| E::Limit)?;
                        k.append(&mut bytes, b"\nextern crate self as ")
                            .map_err(|_| E::Limit)?;
                        k.append(&mut bytes, self.entry.as_bytes())
                            .map_err(|_| E::Limit)?;
                        k.append(&mut bytes, b";\nmod source_activations;\n")
                            .map_err(|_| E::Limit)?;
                        next.bytes = k.finish(bytes).map_err(|_| E::Limit)?;
                        next.content = k.digest(&next.bytes).map_err(|_| E::Limit)?;
                        for mapping in &mut origins.mappings {
                            k.unit()?;
                            if k.equal(&mapping.artifact, &next.path)? {
                                mapping.artifact_content = k.copy(&next.content)?;
                            }
                        }
                        next
                    } else if k
                        .compare_bytes(original.path.as_bytes(), b"src/definitions.rs")?
                        .is_eq()
                    {
                        install_setup(original, setup, &mut origins, k)?
                    } else if k
                        .compare_bytes(original.path.as_bytes(), b"origins.json")?
                        .is_eq()
                    {
                        if origin_file.is_some() {
                            return Err(E::DuplicateKey);
                        }
                        origin_file = Some(original);
                        continue;
                    } else {
                        file(original, k)?
                    };
                    bytes = bytes.checked_add(next.bytes.len() as u64).ok_or(E::Limit)?;
                    files.push(next);
                }
                let original = origin_file.ok_or(E::MissingReference)?;
                let encoded = k.key(&origins)?;
                bytes = bytes.checked_add(encoded.len() as u64).ok_or(E::Limit)?;
                files.push(ArtifactFile {
                    path: k.copy(&original.path)?,
                    kind: original.kind,
                    content: k.digest(&encoded).map_err(|_| E::Limit)?,
                    bytes: encoded,
                    media_type: k.copy(&original.media_type)?,
                    origin_ids: k.copy(&original.origin_ids)?,
                });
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
            crate::semantic::render::rust::admission::rejected,
        )
    }
}

impl RustTargetEmissionV1<'_> {
    /// Check that the final assembly carries this draft's exact definitions setup.
    pub fn validate_source_definitions_v1(
        &self,
        assembly: &PreparedTargetTypesV1,
        setup: RustSourceSetupV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.request_with_work(work)?;
        let actual = assembly.read_with_work(work)?;
        work.with_wire(
            self.request,
            |k| {
                let path = "src/definitions.rs";
                let mut original = None;
                for file in &self.types.rendered.files {
                    if k.compare_bytes(file.path.as_bytes(), path.as_bytes())?
                        .is_eq()
                    {
                        if original.replace(file).is_some() {
                            return Err(E::DuplicateKey);
                        }
                    }
                }
                let mut origins = k.copy(&self.types.rendered.origins)?;
                let expected =
                    install_setup(original.ok_or(E::MissingReference)?, setup, &mut origins, k)?;
                let bytes = actual.artifacts.get(path).ok_or(E::MissingReference)?;
                if !k.compare_bytes(&expected.bytes, bytes)?.is_eq() {
                    return Err(E::ProjectionMismatch);
                }
                Ok(())
            },
            crate::semantic::render::rust::admission::rejected,
        )
    }
}
