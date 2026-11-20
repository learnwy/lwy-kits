//! Ordinary binding declarations join their actual target modules before S6–S8.
use super::super::super::text::*;
use crate::semantic::render::typescript::batch::binding_batch::{
    BindingBatch, BindingDeclarations,
};
use crate::semantic::render::typescript::package::assembly::collect;
use crate::semantic::render::typescript::package::core::{model::*, output::TypeDraft};
use crate::semantic::{
    graph::OriginId,
    render_control::SourceTypeRenderErrorV1,
    request::{ByteRange, GeneratedMapping, MappingRole},
    symbol::*,
    target_resource::{SourceTargetWorkV1, SymbolBindingV1, TargetResourceReadErrorV1 as E},
};

/// Imports are planned once for the actual module, including any cross-module
/// graph/support/control names. No target path or type is reconstructed here.
pub(in crate::semantic::render::typescript::package) struct BindingModule<'a> {
    pub module: &'a Vec<String>,
    pub path: &'a String,
    pub imports: Option<&'a [TypeScriptTokenV1<'a>]>,
}
struct Placement {
    declaration: usize,
    artifact: String,
    span: ByteRange,
}
pub(in crate::semantic::render::typescript::package) struct CollectedBindings<'f> {
    pub declarations: BindingDeclarations<'f>,
    pub symbols: Vec<SymbolBindingV1>,
}

/// Consume fragment bytes exactly once while retaining independent actual role
/// and control facts for the bound finalizer. A binding may span several modules.
pub(in crate::semantic::render::typescript::package) fn collect<'f>(
    batch: BindingBatch<'f>,
    modules: &mut [BindingModule<'_>],
    output: &mut TypeDraft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CollectedBindings<'f>, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            for (index, module) in modules.iter().enumerate() {
                k.path(module.path)?;
                if !module.path.ends_with(".ts") {
                    return Err(E::SymbolMismatch);
                }
                let path = k.path_key(module.path)?;
                for prior in &modules[..index] {
                    k.unit()?;
                    let prior = k.path_key(prior.path)?;
                    if k.compare_bytes(&path, &prior)?.is_eq() {
                        return Err(E::DuplicateKey);
                    }
                }
            }
            Ok(())
        },
        rejected,
    )?;
    let (file, mut declarations) = batch.into_parts();
    let records = declarations.records(owner)?;
    let mut locations = reserve(records.len(), owner)?;
    let mut symbols = reserve(records.len(), owner)?;
    for (index, record) in records.iter().enumerate() {
        let selected = owner.with_wire(
            request,
            |k| {
                let mut selected = None;
                for (index, module) in modules.iter().enumerate() {
                    k.unit()?;
                    if k.equal(&record.symbol.module, module.module)? {
                        if selected.is_some() {
                            return Err(E::DuplicateKey);
                        }
                        selected = Some(index);
                    }
                }
                selected.ok_or(E::MissingReference)
            },
            rejected,
        )?;
        let module = &mut modules[selected];
        let prefix = match module.imports.take() {
            Some(imports) => {
                let tokens = super::super::super::tokens::module_prefix(imports, owner)?;
                emit_typescript_declaration_text_with_work_v1(
                    &[TypeScriptDeclarationV1 {
                        tokens: &tokens,
                        origin: record.origin,
                    }],
                    owner,
                )?
                .bytes
            }
            _ => vec![],
        };
        let (Ok(start), Ok(end)) = (
            usize::try_from(record.declaration_start),
            usize::try_from(record.declaration_end),
        ) else {
            return owner.reject(rejected(E::Limit));
        };
        let Some(body) = file.bytes.get(start..end) else {
            return owner.reject(rejected(E::SymbolMismatch));
        };
        let length = (prefix.len() as u64)
            .checked_add(body.len() as u64)
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
        let mut buffer = owner.buffer(length)?;
        owner.append(&mut buffer, &prefix)?;
        owner.append(&mut buffer, body)?;
        let bytes = owner.finish(buffer)?;
        let content = owner.digest(&bytes)?;
        let fragment = owner.with_wire(
            request,
            |k| {
                Ok(ArtifactFile {
                    path: k.copy(module.path)?,
                    kind: ArtifactKind::Header,
                    media_type: k.copy(&file.media_type)?,
                    origin_ids: k.copy(&vec![record.origin])?,
                    bytes,
                    content,
                })
            },
            rejected,
        )?;
        let placed = collect::append_header(output, fragment, owner)?;
        let declaration_start = placed
            .offset
            .checked_add(prefix.len() as u64)
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
        let declaration_end = declaration_start
            .checked_add(body.len() as u64)
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
        let location = owner.with_wire(
            request,
            |k| {
                let mut target = k.copy(record.symbol)?;
                target.artifact = k.copy(module.path)?;
                let span = ByteRange {
                    start: declaration_start,
                    end: declaration_end,
                };
                Ok((
                    Placement {
                        declaration: index,
                        artifact: k.copy(module.path)?,
                        span: k.copy(&span)?,
                    },
                    SymbolBindingV1 {
                        target,
                        declaration_start,
                        declaration_end,
                        origin: record.origin,
                        helpers: vec![],
                    },
                    GeneratedMapping {
                        artifact: k.copy(module.path)?,
                        artifact_content: k.copy(&placed.content)?,
                        generated: span,
                        origins: k.copy(&vec![record.origin])?,
                        role: MappingRole::Declaration,
                    },
                ))
            },
            rejected,
        )?;
        if !prefix.is_empty() {
            let mapping = mapping(
                module.path,
                &placed.content,
                placed.offset,
                declaration_start,
                record.origin,
                MappingRole::GeneratedGlue,
                owner,
            )?;
            collect::append(
                &mut output.write().rendered.origins.mappings,
                [mapping],
                1,
                owner,
            )?;
        }
        locations.push(location.0);
        symbols.push(location.1);
        collect::append(
            &mut output.write().rendered.origins.mappings,
            [location.2],
            1,
            owner,
        )?;
    }
    drop(records);
    for location in locations {
        declarations.place(
            location.declaration,
            &location.artifact,
            &location.span,
            owner,
        )?;
    }
    owner.poll()?;
    Ok(CollectedBindings {
        declarations,
        symbols,
    })
}

#[cfg(test)]
mod tests;

fn mapping(
    path: &String,
    content: &crate::semantic::graph::Digest,
    start: u64,
    end: u64,
    origin: OriginId,
    role: MappingRole,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<GeneratedMapping, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            Ok(GeneratedMapping {
                artifact: k.copy(path)?,
                artifact_content: k.copy(content)?,
                generated: ByteRange { start, end },
                origins: k.copy(&vec![origin])?,
                role,
            })
        },
        rejected,
    )
}
