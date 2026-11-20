//! Direct aggregate boundaries for APP's closed LRange witness.
use super::range;
use crate::semantic::render::kotlin::{shape, text::Text};
use crate::semantic::{
    graph::*,
    range_protocol::RangeProtocolBindingV1,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::kotlin::emission) struct Plan {
    children: [Option<TypeId>; 2],
    pub carrier: [bool; 2],
    template: &'static str,
}

pub(in crate::semantic::render::kotlin::emission) fn plan(
    request: &TypeEmissionRequest,
    node: &TypeNode,
    bindings: &[RangeProtocolBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<Option<Plan>, E> {
    let template = match node.shape {
        TypeShape::Option(_) => include_str!("nested_range/option.kt.in"),
        TypeShape::List(_) => include_str!("nested_range/list.kt.in"),
        TypeShape::Tuple(_) => include_str!("nested_range/tuple.kt.in"),
        _ => return Ok(None),
    };
    let Some(aggregate) = shape::aggregate(&node.shape) else {
        return Ok(None);
    };
    let mut carrier = [false; 2];
    for (index, child) in aggregate.children.into_iter().flatten().enumerate() {
        if matches!(
            shape::find(&request.graph.nodes, child, k)?.shape,
            TypeShape::Range(_)
        ) {
            carrier[index] = range::binding(bindings, child, k)?.is_some();
        }
    }
    if !carrier.iter().any(|selected| *selected) {
        return Ok(None);
    }
    Ok(Some(Plan {
        children: aggregate.children,
        carrier,
        template,
    }))
}

pub(in crate::semantic::render::kotlin::emission) fn declaration(
    out: &mut Text,
    nodes: &[TypeNode],
    id: TypeId,
    plan: Plan,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut needs_nullable = false;
    for (index, token) in plan.template.split('@').enumerate() {
        if index % 2 == 0 {
            out.push(token, k)?;
            continue;
        }
        if token == "self" {
            shape::ty(out, id, k)?;
            continue;
        }
        let (operand, action) = token.split_once('_').ok_or(E::Encoding)?;
        let index = match operand {
            "first" => 0,
            "second" => 1,
            _ => return Err(E::Encoding),
        };
        let child = plan.children[index].ok_or(E::MissingReference)?;
        let carrier = plan.carrier[index];
        match action {
            "type" => shape::ty(out, child, k)?,
            "carrier" if carrier => out.push("LRange", k)?,
            "carrier" => shape::ty(out, child, k)?,
            "witness" if carrier => {
                shape::ty(out, child, k)?;
                out.push(".witness()", k)?;
            }
            "witness" => needs_nullable |= shape::witness(out, nodes, child, k)?,
            "in" => {
                out.push(if index == 0 { "first" } else { "second" }, k)?;
                if carrier {
                    out.push(".owner", k)?;
                }
            }
            "out" if carrier => {
                shape::ty(out, child, k)?;
                out.push(".fromOwner(it)", k)?;
            }
            "out" => out.push("it", k)?,
            _ => return Err(E::Encoding),
        }
    }
    out.push(include_str!("nested_range/call.kt.in"), k)?;
    if needs_nullable {
        out.push(
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/semantic/render/kotlin/emission/nullable-witness.kt.in"
            )),
            k,
        )?;
    }
    Ok(())
}
