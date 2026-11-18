//! Anchored structural correspondence; SchemaIds are never guessed from graph order.
use crate::semantic::render::c::{context::*, output::Ledger};
use crate::semantic::{codec_plan::*, graph::*, validate::*};
use std::collections::{BTreeMap, BTreeSet};
pub(in crate::semantic::render::c) fn bindings(
    valid: &ValidatedRequest<'_>,
    plan: &CodecPlan,
    ledger: &mut Ledger<'_>,
) -> Result<BTreeMap<SchemaId, TypeId>, RenderRejected> {
    let mut pending = vec![(plan.schema.root, plan.root)];
    let mut result = BTreeMap::new();
    let mut types = BTreeSet::new();
    while let Some((sid, ty)) = pending.pop() {
        ledger.charge(1)?;
        if let Some(prior) = result.get(&sid) {
            if *prior != ty {
                return Err(mismatch(ValidationIssue::Schema));
            }
            continue;
        }
        if !types.insert(ty) {
            return Err(mismatch(ValidationIssue::Schema));
        }
        let shape = &valid.node(ty).ok_or_else(missing)?.shape;
        let schema = plan.schema.definitions.get(&sid).ok_or_else(missing)?;
        ledger.charge(shape.payload_reference_count().ok_or_else(missing)?)?;
        match (shape, schema) {
            (TypeShape::Scalar(a), SchemaNode::Scalar(b)) if a == b => {}
            (TypeShape::Scalar(ScalarKind::Never), SchemaNode::Never) => {}
            (TypeShape::Tuple(a), SchemaNode::Tuple(b)) if a.len() == b.len() => {
                pending.extend(b.iter().copied().zip(a.iter().copied()))
            }
            (
                TypeShape::Array { element, length },
                SchemaNode::Array {
                    element: b,
                    length: Some(n),
                },
            ) if length == n => pending.push((*b, *element)),
            (
                TypeShape::List(a),
                SchemaNode::Array {
                    element: b,
                    length: None,
                },
            ) => pending.push((*b, *a)),
            (
                TypeShape::Map { key, value },
                SchemaNode::Map {
                    key: a, value: b, ..
                },
            ) => pending.extend([(*a, *key), (*b, *value)]),
            (TypeShape::Set(a), SchemaNode::Set(b))
            | (TypeShape::Option(a), SchemaNode::Option(b))
            | (TypeShape::Nullable(a), SchemaNode::Nullable(b))
            | (TypeShape::Presence(a), SchemaNode::Presence(b)) => pending.push((*b, *a)),
            (TypeShape::Result { ok, error }, SchemaNode::Result { ok: a, error: b }) => {
                pending.extend([(*a, *ok), (*b, *error)])
            }
            (
                TypeShape::Outcome { success, error },
                SchemaNode::Outcome {
                    success: a,
                    error: b,
                },
            ) => pending.extend([(*a, *success), (*b, *error)]),
            (TypeShape::Record { fields, .. }, SchemaNode::Record { fields: wire, .. }) => {
                fields_bindings(fields, wire, &mut pending)?
            }
            (TypeShape::Enum { cases, .. }, SchemaNode::Enum { wire_values, .. })
                if cases.iter().map(|c| &c.wire_name).eq(wire_values.iter()) => {}
            (
                TypeShape::Union { tag, cases, .. },
                SchemaNode::Union {
                    tag: wire_tag,
                    cases: wire,
                    ..
                },
            ) if tag == wire_tag && cases.len() == wire.len() => {
                ledger.charge(cases.len())?;
                for (c, w) in cases.iter().zip(wire) {
                    if c.tag != w.tag {
                        return Err(mismatch(ValidationIssue::Schema));
                    }
                    fields_bindings(&c.fields, &w.payload, &mut pending)?;
                }
            }
            (TypeShape::Newtype { underlying, .. }, SchemaNode::Newtype { underlying: b, .. }) => {
                pending.push((*b, *underlying))
            }
            _ => return Err(mismatch(ValidationIssue::Schema)),
        }
        result.insert(sid, ty);
    }
    if result.len() != plan.schema.definitions.len() {
        return Err(mismatch(ValidationIssue::Schema));
    }
    Ok(result)
}
fn fields_bindings(
    fields: &[RenderedField],
    wire: &[SchemaField],
    pending: &mut Vec<(SchemaId, TypeId)>,
) -> Result<(), RenderRejected> {
    if fields.len() != wire.len() {
        return Err(mismatch(ValidationIssue::Schema));
    }
    for (f, w) in fields.iter().zip(wire) {
        if f.wire_name != w.wire_name || f.optional != (w.presence == FieldPresence::Optional) {
            return Err(mismatch(ValidationIssue::Schema));
        }
        pending.push((w.child, f.ty));
    }
    Ok(())
}
