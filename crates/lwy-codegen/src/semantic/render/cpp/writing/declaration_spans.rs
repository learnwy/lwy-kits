//! Actual declaration boundaries recorded only during the writing pass.
use crate::semantic::{
    graph::OriginId,
    request::ByteRange,
    symbol::EmittedSymbol,
    target_resource::{SymbolBindingV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
pub(in crate::semantic::render::cpp) fn push(
    spans: &mut Vec<SymbolBindingV1>,
    module: &[&str],
    name: &str,
    origin: OriginId,
    start: u64,
    end: u64,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if start >= end {
        return Err(E::Integrity);
    }
    k.admit_items(
        1 + module.len() as u64
            + name.len() as u64
            + "include/lwy-generated/types.hpp".len() as u64,
    )?;
    spans.try_reserve(1).map_err(|_| E::Limit)?;
    let mut parts = Vec::new();
    parts
        .try_reserve_exact(module.len())
        .map_err(|_| E::Limit)?;
    for part in module {
        k.admit_items(part.len() as u64)?;
        parts.push(text(part, k)?);
    }
    spans.push(SymbolBindingV1 {
        target: EmittedSymbol {
            module: parts,
            name: text(name, k)?,
            artifact: text("include/lwy-generated/types.hpp", k)?,
        },
        declaration_start: start,
        declaration_end: end,
        origin,
        helpers: vec![],
    });
    Ok(())
}

fn text(value: &str, k: &mut Kernel<'_, '_>) -> Result<String, E> {
    k.admit_items(value.len() as u64)?;
    let mut out = String::new();
    out.try_reserve_exact(value.len()).map_err(|_| E::Limit)?;
    out.push_str(value);
    Ok(out)
}
pub(in crate::semantic::render::cpp) fn complete(
    r: &crate::semantic::request::TypeEmissionRequest,
    declarations: &[crate::semantic::render::cpp::pipeline::emission_ir::Declaration],
    readers: &[crate::semantic::render::cpp::writing::scalar_views::ScalarDeclaration],
    spans: &mut Vec<SymbolBindingV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for declaration in declarations {
        push(
            spans,
            &["lwy_generated", "Types"],
            &declaration.operation.target.name,
            declaration.origin,
            declaration.span.start,
            declaration.span.end,
            k,
        )?;
    }
    for reader in readers {
        let origin = k
            .find(&r.graph.nodes, &reader.ty, |n| &n.id)?
            .ok_or(E::MissingReference)?
            .origin;
        push(
            spans,
            &["lwy_generated", "Types"],
            &reader.target.name,
            origin,
            reader.span.start,
            reader.span.end,
            k,
        )?;
    }
    k.sort(spans, |s| &s.target)
}
pub(in crate::semantic::render::cpp) fn map(
    spans: &[SymbolBindingV1],
    file: &mut crate::semantic::symbol::ArtifactFile,
    origins: &mut crate::semantic::request::OriginTable,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    use crate::semantic::request::{GeneratedMapping, MappingRole};
    for span in spans {
        if !k.contains(&file.origin_ids, &span.origin)? {
            k.admit_items(1)?;
            file.origin_ids.try_reserve(1).map_err(|_| E::Limit)?;
            file.origin_ids.push(span.origin);
        }
        k.admit_items(1)?;
        origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
        origins.mappings.push(GeneratedMapping {
            artifact: k.copy(&file.path)?,
            artifact_content: k.copy(&file.content)?,
            generated: ByteRange {
                start: span.declaration_start,
                end: span.declaration_end,
            },
            origins: vec![span.origin],
            role: MappingRole::Declaration,
        });
    }
    Ok(())
}
