//! Actual ordinary codec recipes over public APP workers; Source calls retain their own join.
use super::{
    names, representation,
    source_marks::Marks,
    text::{self, Text},
};
use crate::semantic::{
    codec_plan::*,
    graph::*,
    range_protocol::RangeProtocolBindingV1,
    request::TypeEmissionRequest,
    target_resource::{
        CodecProjectionV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel,
    },
};
mod plan;
mod schema;
mod factory;
mod recipes;
mod root;
pub(super) struct Recipe {
    pub projection: CodecProjectionV1,
    pub nodes: Vec<TypeId>,
}
pub(super) use plan::prepare;

fn node<'a>(
    request: &'a TypeEmissionRequest,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a TypeNode, E> {
    k.find(&request.graph.nodes, &id, |n| &n.id)?
        .ok_or(E::MissingReference)
}
fn token(
    prefix: &str,
    codec: u32,
    id: Option<TypeId>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(prefix, k)?;
    out.unsigned(u64::from(codec), k)?;
    if let Some(id) = id {
        out.push("_t", k)?;
        out.unsigned(u64::from(id.0), k)?;
    }
    Ok(())
}
fn item_type(
    request: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("CoreItem<", k)?;
    representation::at(request, id, representation::Position::Item, out, k)?;
    out.push(">", k)
}
pub(super) fn source(
    request: &TypeEmissionRequest,
    plans: &[Recipe],
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if plans.is_empty() {
        return Ok(());
    }
    for recipe in plans {
        k.unit()?;
        schema::source(recipe, marks, request, out, k)?;
        if !root::native(&node(request, recipe.projection.root, k)?.shape) {
            recipes::source(recipe, request, marks, out, k)?;
        }
        factory::source(recipe, request, marks, out, k)?;
    }
    Ok(())
}
