//! Iterative image expansion, with finite nominal markers across both reference domains.
use super::{
    scalar,
    text::Text,
    value::{Id, Model, Reference, Shape},
};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
#[derive(Clone, Copy)]
pub(super) enum Position {
    Value,
    Item,
    StoredMember,
}
enum Part {
    Node(Id, Position),
    CallableParameter(TypeId),
    Token(&'static str),
}

pub(super) fn image(
    request: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    at(request, id, Position::Value, out, k)
}
pub(super) fn at(
    request: &TypeEmissionRequest,
    id: TypeId,
    position: Position,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let model = Model::new(request, &[], k)?;
    value(&model, Id::Graph(id), position, out, k)
}
pub(super) fn value(
    model: &Model<'_>,
    id: Id,
    position: Position,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let position = if matches!(position, Position::StoredMember)
        && !matches!(model.get(id, k)?.shape, Shape::Callable(_))
    {
        Position::Value
    } else {
        position
    };
    let capacity = model
        .len()
        .checked_mul(3)
        .and_then(|n| n.checked_add(8))
        .ok_or(E::Limit)?;
    k.admit_items(capacity as u64)?;
    let mut pending = Vec::new();
    pending.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    pending.push(Part::Node(model.canonical(id), position));
    while let Some(part) = pending.pop() {
        k.unit()?;
        match part {
            Part::Token(token) => out.push(token, k)?,
            Part::CallableParameter(id) => {
                let name = super::names::type_name(id, u32::MAX, k)?;
                out.push(&name, k)?;
            }
            Part::Node(id, position) => {
                let node = model.get(id, k)?;
                match node.shape {
                    Shape::Scalar(kind) => out.push(scalar::image(kind), k)?,
                    s if s.identity().is_some() => {
                        if matches!(position, Position::Value) {
                            super::nominal::value_name(node.id, out, k)?;
                        } else {
                            out.push("CoreNominalShape<", k)?;
                            super::value::token("LwyNominal", node.id, out, k)?;
                            out.push(">", k)?;
                        }
                    }
                    Shape::Callable(signature) if matches!(position, Position::Value) => {
                        out.push("(borrowing CallContextV1", k)?;
                        for parameter in &signature.parameters {
                            k.unit()?;
                            out.push(", ", k)?;
                            let name = super::names::type_name(parameter.ty, u32::MAX, k)?;
                            out.push(&name, k)?;
                        }
                        out.push(") throws -> ", k)?;
                        pending.push(Part::CallableParameter(signature.returns));
                    }
                    Shape::Callable(_) => {
                        if matches!(position, Position::StoredMember) {
                            out.push("CoreItem<", k)?;
                        }
                        out.push("CoreSourceCallableShape<", k)?;
                        super::value::token("LwySourceCallableKey", node.id, out, k)?;
                        out.push(
                            if matches!(position, Position::StoredMember) {
                                ">>"
                            } else {
                                ">"
                            },
                            k,
                        )?;
                    }
                    Shape::Tuple(fields) if fields.len() == 0 => out.push("LUnit", k)?,
                    Shape::Tuple(fields) if fields.len() == 2 => {
                        let mut fields = fields.iter();
                        let a = fields.next().ok_or(E::MissingReference)?;
                        let b = fields.next().ok_or(E::MissingReference)?;
                        pair(
                            &mut pending,
                            model,
                            position,
                            "CorePair<",
                            "CorePairShape<",
                            a,
                            b,
                            out,
                            k,
                        )?;
                    }
                    Shape::Tuple(_) => {
                        if matches!(position, Position::Value) {
                            super::value::token("LwyProductValue", node.id, out, k)?;
                        } else {
                            out.push("CoreProductShape<", k)?;
                            super::value::token("LwyProduct", node.id, out, k)?;
                            out.push(">", k)?;
                        }
                    }
                    Shape::Array { element, .. } => {
                        if matches!(position, Position::Value) {
                            super::array::value_name(node.id, out, k)?;
                        } else {
                            unary(
                                &mut pending,
                                model,
                                position,
                                "CoreArrayShape<",
                                "CoreArrayShape<",
                                element,
                                false,
                                out,
                                k,
                            )?;
                        }
                    }
                    Shape::List(v) => unary(
                        &mut pending,
                        model,
                        position,
                        "CoreList<",
                        "CoreListShape<",
                        v,
                        false,
                        out,
                        k,
                    )?,
                    Shape::Option(v) => unary(
                        &mut pending,
                        model,
                        position,
                        "CoreOptionShape<",
                        "CoreOptionShape<",
                        v,
                        true,
                        out,
                        k,
                    )?,
                    Shape::Nullable(v) => unary(
                        &mut pending,
                        model,
                        position,
                        "CoreNullableShape<",
                        "CoreNullableShape<",
                        v,
                        true,
                        out,
                        k,
                    )?,
                    Shape::Presence(v) => unary(
                        &mut pending,
                        model,
                        position,
                        "CorePresenceShape<",
                        "CorePresenceShape<",
                        v,
                        true,
                        out,
                        k,
                    )?,
                    Shape::Result { ok, error } => sum(
                        &mut pending,
                        model,
                        position,
                        "CoreResultShape<",
                        ok,
                        error,
                        out,
                        k,
                    )?,
                    Shape::Outcome { success, error } => sum(
                        &mut pending,
                        model,
                        position,
                        "CoreOutcomeShape<",
                        success,
                        error,
                        out,
                        k,
                    )?,
                    Shape::Range(integer) => unary(
                        &mut pending,
                        model,
                        position,
                        "LRange<",
                        "LRange<",
                        integer,
                        false,
                        out,
                        k,
                    )?,
                    _ => return Err(E::ProjectionMismatch),
                }
                if pending.len() > capacity {
                    return Err(E::Limit);
                }
            }
        }
    }
    Ok(())
}
#[expect(
    clippy::too_many_arguments,
    reason = "The finite image writer retains the original reference domain, position and meter."
)]
fn unary(
    pending: &mut Vec<Part>,
    model: &Model<'_>,
    position: Position,
    value: &'static str,
    item: &'static str,
    child: Reference<'_>,
    envelope: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if envelope && matches!(position, Position::Value) {
        out.push("CoreItem<", k)?;
        pending.push(Part::Token(">"));
    }
    out.push(
        if matches!(position, Position::Value) {
            value
        } else {
            item
        },
        k,
    )?;
    pending.push(Part::Token(">"));
    pending.push(Part::Node(model.resolve(child, k)?, Position::Item));
    Ok(())
}
#[expect(
    clippy::too_many_arguments,
    reason = "Ordered concrete arguments and the original meter remain explicit."
)]
fn pair(
    pending: &mut Vec<Part>,
    model: &Model<'_>,
    position: Position,
    value: &'static str,
    item: &'static str,
    left: Reference<'_>,
    right: Reference<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(
        if matches!(position, Position::Value) {
            value
        } else {
            item
        },
        k,
    )?;
    pending.push(Part::Token(">"));
    pending.push(Part::Node(model.resolve(right, k)?, Position::Item));
    pending.push(Part::Token(", "));
    pending.push(Part::Node(model.resolve(left, k)?, Position::Item));
    Ok(())
}
#[expect(
    clippy::too_many_arguments,
    reason = "Sum envelopes preserve the selected concrete argument order."
)]
fn sum(
    pending: &mut Vec<Part>,
    model: &Model<'_>,
    position: Position,
    marker: &'static str,
    left: Reference<'_>,
    right: Reference<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if matches!(position, Position::Value) {
        out.push("CoreItem<", k)?;
        pending.push(Part::Token(">"));
    }
    pair(
        pending, model, position, marker, marker, left, right, out, k,
    )
}

/// Only ordinary value edges admitted by this implementation stage.
pub(super) fn children(shape: &TypeShape) -> [Option<TypeId>; 2] {
    match shape {
        TypeShape::Tuple(fields) if fields.len() == 2 => [Some(fields[0]), Some(fields[1])],
        TypeShape::List(child)
        | TypeShape::Array { element: child, .. }
        | TypeShape::Option(child)
        | TypeShape::Nullable(child)
        | TypeShape::Presence(child) => [Some(*child), None],
        TypeShape::Result { ok, error } => [Some(*ok), Some(*error)],
        TypeShape::Outcome { success, error } => [Some(*success), Some(*error)],
        _ => [None, None],
    }
}
