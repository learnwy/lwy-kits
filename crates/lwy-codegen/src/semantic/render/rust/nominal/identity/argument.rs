use crate::semantic::render::rust::{
    representation as rep,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

enum Part<'a> {
    Type(TypeId),
    Declaration(&'a RenderSymbolId),
    Number(u64),
    Literal(&'static str),
    Exit(TypeId),
}

pub(super) fn canonical(
    r: &TypeEmissionRequest,
    root: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let mut edges = 0usize;
    for n in &r.graph.nodes {
        k.unit()?;
        let count = match &n.shape {
            TypeShape::List(_) | TypeShape::Nullable(_) | TypeShape::Presence(_) => 1,
            shape => rep::identity(shape).map_or(0, |i| {
                i.type_arguments
                    .len()
                    .saturating_add(i.const_arguments.len())
            }),
        };
        edges = edges.checked_add(count).ok_or(E::Limit)?;
    }
    let capacity = edges
        .checked_mul(4)
        .and_then(|n| {
            r.graph
                .nodes
                .len()
                .checked_mul(8)
                .and_then(|m| n.checked_add(m))
        })
        .and_then(|n| n.checked_add(8))
        .ok_or(E::Limit)?;
    text::string(k, |o, k| source(r, root, capacity, o, k))
}
fn source(
    r: &TypeEmissionRequest,
    root: TypeId,
    capacity: usize,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.admit_items((capacity + r.graph.nodes.len()) as u64)?;
    let mut stack = Vec::new();
    let mut active = Vec::new();
    stack.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    active
        .try_reserve_exact(r.graph.nodes.len())
        .map_err(|_| E::Limit)?;
    stack.push(Part::Type(root));
    while let Some(part) = stack.pop() {
        k.unit()?;
        match part {
            Part::Literal(s) => o.push(s, k)?,
            Part::Number(n) => o.unsigned(n, k)?,
            Part::Declaration(d) => {
                let bytes = k.key(d)?;
                for _ in &bytes {
                    k.unit()?;
                }
                o.push(std::str::from_utf8(&bytes).map_err(|_| E::Encoding)?, k)?;
            }
            Part::Exit(id) => {
                if active.pop() != Some(id) {
                    return Err(E::GraphInvalid);
                }
            }
            Part::Type(id) => {
                for previous in &active {
                    k.unit()?;
                    if *previous == id {
                        return Err(E::GraphInvalid);
                    }
                }
                if active.len() == r.graph.nodes.len() {
                    return Err(E::Limit);
                }
                active.push(id);
                stack.push(Part::Exit(id));
                let node = rep::node(r, id, k)?;
                if let Some(identity) = rep::identity(&node.shape) {
                    stack.push(Part::Literal("]] }"));
                    for (i, c) in identity.const_arguments.iter().enumerate().rev() {
                        k.unit()?;
                        stack.push(Part::Number(*c));
                        if i > 0 {
                            stack.push(Part::Literal(","));
                        }
                    }
                    stack.push(Part::Literal("],["));
                    for (i, t) in identity.type_arguments.iter().enumerate().rev() {
                        k.unit()?;
                        stack.push(Part::Type(*t));
                        if i > 0 {
                            stack.push(Part::Literal(","));
                        }
                    }
                    stack.push(Part::Literal(",["));
                    stack.push(Part::Declaration(&identity.declaration));
                    stack.push(Part::Literal("{\"nominal\":["));
                } else {
                    match node.shape {
                        TypeShape::Scalar(_) => {
                            let bytes = k.key(&node.shape)?;
                            for _ in &bytes {
                                k.unit()?;
                            }
                            o.push(std::str::from_utf8(&bytes).map_err(|_| E::Encoding)?, k)?;
                        }
                        TypeShape::List(child)
                        | TypeShape::Nullable(child)
                        | TypeShape::Presence(child) => {
                            stack.push(Part::Literal("}"));
                            stack.push(Part::Type(child));
                            stack.push(Part::Literal(match node.shape {
                                TypeShape::List(_) => "{\"list\":",
                                TypeShape::Nullable(_) => "{\"nullable\":",
                                _ => "{\"presence\":",
                            }));
                        }
                        _ => return Err(E::HelperMismatch),
                    }
                }
            }
        }
        if stack.len() > capacity {
            return Err(E::Limit);
        }
    }
    Ok(())
}
