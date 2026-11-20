//! Original graph declarations share actual module files on every structural route.
mod placements;
#[cfg(test)]
mod tests;
use super::super::super::{
    names::GraphName,
    representation::TypeIr,
    tokens::Tokens,
    work::EmissionWork,
};
use crate::semantic::render::typescript::batch::type_batch::{self, AliasPlan, TypeBatchInput};
use super::aliases;
use crate::semantic::render::typescript::package::assembly::{collect, imports, json::Json};
use crate::semantic::render::typescript::package::core::{model::*, output::TypeDraft};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    request::TypeEmissionRequest,
    target_resource::{SymbolBindingV1, TargetResourceReadErrorV1 as E},
    target_types::TargetRenderOptionsV1,
};

/// These are actual declaration facts, not a completed ordinary API or a bound
/// resource. The caller still supplies operations, layouts, codecs and package
/// artifacts before its final admission/publication stage.
pub(in crate::semantic::render::typescript::package) fn emit<'r>(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    ir: &[TypeIr<'_>],
    graph: &[GraphName],
    output: &mut TypeDraft,
    owner: &mut impl EmissionWork<'r>,
) -> Result<Vec<SymbolBindingV1>, SourceTypeRenderErrorV1> {
    let aliases = aliases::plan(request, ir.len(), owner)?;
    let located = placements::aliases(&aliases, request, options, owner)?;
    let groups = placements::groups(graph, &located, owner)?;
    let prefix = if groups.is_empty() {
        vec![]
    } else {
        imports::declarations(options, owner)?
    };
    let mut bindings = reserve(
        graph
            .len()
            .checked_add(aliases.len())
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?,
        owner,
    )?;
    for group in &groups {
        owner.unit()?;
        let mut types = reserve(ir.len(), owner)?;
        for ty in ir {
            owner.unit()?;
            let name = owner.with_wire(
                request,
                |k| {
                    k.find(graph, &ty.id, |name| &name.id)?
                        .ok_or(E::MissingReference)
                },
                rejected,
            )?;
            if owner
                .compare_bytes(name.artifact.as_bytes(), group.path.as_bytes())?
                .is_eq()
            {
                types.push(ty);
            }
        }
        let mut aliases_in_group = reserve(located.len(), owner)?;
        for alias in &located {
            owner.unit()?;
            if owner
                .compare_bytes(alias.path.as_bytes(), group.path.as_bytes())?
                .is_eq()
            {
                aliases_in_group.push(AliasPlan {
                    source: alias.alias.source,
                    local: &alias.alias.local,
                });
            }
        }
        // Imports own their exact confined module strings before the token list
        // borrows them. Declaration emission does not expand graph recursion.
        let mut dependencies = reserve(graph.len(), owner)?;
        for name in graph {
            owner.unit()?;
            if owner
                .compare_bytes(name.artifact.as_bytes(), group.path.as_bytes())?
                .is_eq()
            {
                continue;
            }
            let Some(stem) = name.artifact.strip_suffix(".ts") else {
                return owner.reject(rejected(E::SymbolMismatch));
            };
            dependencies.push((Json::path("#lwy/", stem, ".js", owner)?, name));
        }
        let mut tokens = Tokens::new();
        for token in &prefix {
            tokens.push(*token, owner)?;
        }
        for (module, name) in &dependencies {
            owner.unit()?;
            imports::module_import(&mut tokens, module, &name.local, &name.local, owner)?;
        }
        let tokens = tokens.finish();
        let batch = type_batch::emit(
            &TypeBatchInput {
                path: group.path,
                module: group.module,
                types: &types,
                names: graph,
                aliases: &aliases_in_group,
                ports: &imports::PORTS,
                imports: &tokens,
                glue_origin: group.origin,
            },
            owner,
        )?;
        let actual = collect::type_batch(output, batch, owner)?;
        let count = actual.len();
        collect::append(&mut bindings, actual, count, owner)?;
    }
    Ok(bindings)
}
