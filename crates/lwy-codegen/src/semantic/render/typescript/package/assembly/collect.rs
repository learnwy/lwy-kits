//! Adopt flat emitter output only after reserving every destination allocation.
mod paths;
#[cfg(test)]
mod header;
#[cfg(test)]
use crate::semantic::render::typescript::batch::type_batch::TypeBatch;
use super::super::super::work::EmissionWork;
use crate::semantic::render::typescript::package::core::{model::*, output::TypeDraft};
#[cfg(test)]
use crate::semantic::target_resource::SymbolBindingV1;
use crate::semantic::{
    graph::OriginId, render_control::SourceTypeRenderErrorV1, request::*, symbol::*,
    target_resource::TargetResourceReadErrorV1 as E,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) use header::append_header;

pub(in crate::semantic::render::typescript::package) fn append<'r, T>(
    target: &mut Vec<T>,
    values: impl IntoIterator<Item = T>,
    count: usize,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let Some(capacity) = target.len().checked_add(count) else {
        return owner.reject(rejected(E::Limit));
    };
    owner.admit_items(capacity as u64)?;
    if target.capacity() < capacity {
        for _ in target.iter() {
            owner.unit()?;
        }
        if target.try_reserve_exact(count).is_err() {
            return owner.reject(rejected(E::Limit));
        }
    }
    for value in values {
        owner.unit()?;
        target.push(value);
    }
    Ok(())
}

pub(in crate::semantic::render::typescript::package) fn artifact<'r>(
    draft: &mut Draft,
    file: ArtifactFile,
    origin: OriginId,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    type_artifact(&mut draft.output, file, Some(origin), owner)
}

pub(in crate::semantic::render::typescript::package) fn type_artifact<'r>(
    output: &mut TypeDraft,
    file: ArtifactFile,
    origin: Option<OriginId>,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    path_available(output, &file, owner)?;
    let request = owner.request();
    let mapping = if let Some(origin) = origin {
        Some(owner.with_wire(
            request,
            |k| {
                Ok(GeneratedMapping {
                    artifact: k.copy(&file.path)?,
                    artifact_content: k.copy(&file.content)?,
                    generated: ByteRange {
                        start: 0,
                        end: file.bytes.len() as u64,
                    },
                    origins: k.copy(&vec![origin])?,
                    role: MappingRole::GeneratedGlue,
                })
            },
            rejected,
        )?)
    } else {
        None
    };
    let types = output.write();
    if let Some(mapping) = mapping {
        append(&mut types.rendered.origins.mappings, [mapping], 1, owner)?;
    }
    append(&mut types.rendered.files, [file], 1, owner)
}

/// A declaration batch already records complete prefix/declaration mappings.
/// Adopt those actual spans once; a bare output needs no resource projection.
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) fn type_batch<'r>(
    output: &mut TypeDraft,
    batch: TypeBatch,
    owner: &mut impl EmissionWork<'r>,
) -> Result<Vec<SymbolBindingV1>, SourceTypeRenderErrorV1> {
    path_available(output, &batch.file, owner)?;
    let TypeBatch {
        file,
        symbols,
        aliases,
        bindings,
        mappings,
    } = batch;
    let types = output.write();
    let count = symbols.len();
    append(&mut types.rendered.symbols, symbols, count, owner)?;
    let count = aliases.len();
    append(&mut types.rendered.alias_symbols, aliases, count, owner)?;
    let count = mappings.len();
    append(&mut types.rendered.origins.mappings, mappings, count, owner)?;
    append(&mut types.rendered.files, [file], 1, owner)?;
    Ok(bindings)
}

fn path_available<'r>(
    output: &TypeDraft,
    file: &ArtifactFile,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    paths::destination(output, file, paths::Destination::NewArtifact, owner)?;
    Ok(())
}
