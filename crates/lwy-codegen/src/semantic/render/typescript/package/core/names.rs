//! Request-local type/module names preserve root order and original identity associations.
use super::super::super::names::own_text;
#[cfg(test)]
use super::super::super::names::{GraphName, indexed};
#[cfg(test)]
use super::model::*;
#[cfg(test)]
use crate::semantic::target_binding_plan::{PreparedTargetBindingV1, TargetBindingPreInputsV1};
#[cfg(test)]
use crate::semantic::target_resource::SourceTargetWorkV1;
use crate::semantic::target_resource::TargetResourceReadErrorV1 as E;
#[cfg(test)]
use crate::semantic::{
    graph::*, render_control::SourceTypeRenderErrorV1, request::*, target_types::*,
};

/// Logical source names and concrete artifact placement have separate owners.
/// Scalar names cannot override an explicit module root with types.ts.
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) fn for_binding(
    prepared: &PreparedTargetBindingV1<'_>,
    facts: &TargetBindingPreInputsV1<'_>,
    options: &TargetRenderOptionsV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<GraphName>, SourceTypeRenderErrorV1> {
    let mut logical = super::super::super::names::graph_names(prepared, facts, owner)?;
    let located = graph_names(owner.request(), options, owner)?;
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            for name in &mut logical {
                let location = k
                    .find(&located, &name.id, |location| &location.id)?
                    .ok_or(E::MissingReference)?;
                let mut qualified = name.local.len() as u64;
                for segment in &location.module {
                    k.unit()?;
                    qualified = qualified
                        .checked_add(segment.len() as u64 + 1)
                        .ok_or(E::Limit)?;
                }
                if qualified > facts.name_limits.qualified
                    || location.artifact.len() as u64 > facts.name_limits.path
                {
                    return Err(E::Limit);
                }
                name.module = k.copy(&location.module)?;
                name.artifact = k.copy(&location.artifact)?;
            }
            Ok(logical)
        },
        rejected,
    )
}

#[cfg(test)]
pub(in crate::semantic::render::typescript::package) fn graph_names<'r>(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    owner: &mut impl super::super::super::work::EmissionWork<'r>,
) -> Result<Vec<GraphName>, SourceTypeRenderErrorV1> {
    owner.with_wire(
        request,
        |k| {
            let mut order = Vec::new();
            k.admit_items(request.graph.nodes.len() as u64)
                .map_err(|_| E::Limit)?;
            order
                .try_reserve_exact(request.graph.nodes.len())
                .map_err(|_| E::Limit)?;
            // Root ordering is supplied by the request; numeric TypeIds are lookup keys.
            for root in &request.graph.roots {
                k.unit()?;
                let node = k
                    .find(&request.graph.nodes, root, |node| &node.id)?
                    .ok_or(E::MissingReference)?;
                let mut seen = false;
                for previous in &order {
                    k.unit()?;
                    seen |= *previous == node.id;
                }
                if !seen {
                    order.push(node.id);
                }
            }
            for node in &request.graph.nodes {
                k.unit()?;
                let mut seen = false;
                for previous in &order {
                    k.unit()?;
                    seen |= *previous == node.id;
                }
                if !seen {
                    order.push(node.id);
                }
            }
            let mut output = Vec::new();
            output
                .try_reserve_exact(order.len())
                .map_err(|_| E::Limit)?;
            for (index, id) in order.into_iter().enumerate() {
                let node = k
                    .find(&request.graph.nodes, &id, |node| &node.id)?
                    .ok_or(E::MissingReference)?;
                let identity = node.shape.identity().map(|identity| &identity.declaration);
                let identity = if let TypeShape::Resource(declaration) = &node.shape {
                    Some(declaration)
                } else {
                    identity
                };
                let root = if let Some(identity) = identity {
                    Some(
                        k.find(&options.package.module_roots, &identity.module, |root| {
                            &root.module
                        })?
                        .ok_or(E::MissingReference)?,
                    )
                } else {
                    options.package.module_roots.first()
                };
                let (module, path) = if let Some(root) = root {
                    let selected = k
                        .find(&request.module_names, &root.module, |module| &module.module)?
                        .ok_or(E::MissingReference)?;
                    (k.copy(&selected.target)?, path(&root.path, k)?)
                } else {
                    (vec![own_text("types", k)?], own_text("types.ts", k)?)
                };
                let local = indexed("LType_S", index, k)?;
                if local.len() > options.package.symbol_limit as usize {
                    return Err(E::Limit);
                }
                output.push(GraphName {
                    id,
                    local,
                    module,
                    artifact: path,
                    origin: node.origin,
                });
            }
            Ok(output)
        },
        rejected,
    )
}
pub(in crate::semantic::render::typescript::package) fn path(
    value: &str,
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<String, E> {
    k.path(value)?;
    let mut output = own_text(value, k)?;
    if !value.as_bytes().ends_with(b".ts") {
        let suffix = "/types.ts";
        k.admit_items(suffix.len() as u64).map_err(|_| E::Limit)?;
        output
            .try_reserve_exact(suffix.len())
            .map_err(|_| E::Limit)?;
        for scalar in suffix.chars() {
            k.unit()?;
            output.push(scalar);
        }
    }
    Ok(output)
}
