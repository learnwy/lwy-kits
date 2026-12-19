use super::text::Text;
use crate::semantic::{
    graph::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

#[derive(Clone, Copy)]
pub(super) struct Scalar {
    pub target: &'static str,
    pub witness: Option<&'static str>,
    pub owned: bool,
}

pub(super) fn scalar(kind: ScalarKind) -> Option<Scalar> {
    let (target, witness, owned) = match kind {
        ScalarKind::Bool => ("Boolean", Some("BOOL"), false),
        ScalarKind::Unit => ("LUnit", Some("UNIT"), false),
        ScalarKind::Never => ("Nothing", Some("NEVER"), false),
        ScalarKind::Int8 => ("Byte", Some("INT8"), false),
        ScalarKind::Int16 => ("Short", Some("INT16"), false),
        ScalarKind::Int32 => ("Int", Some("INT32"), false),
        ScalarKind::Int64 => ("Long", Some("INT64"), false),
        ScalarKind::UInt8 => ("UByte", Some("UINT8"), false),
        ScalarKind::UInt16 => ("UShort", Some("UINT16"), false),
        ScalarKind::UInt32 => ("UInt", Some("UINT32"), false),
        ScalarKind::UInt64 => ("ULong", Some("UINT64"), false),
        ScalarKind::Scalar => ("LScalar", Some("SCALAR"), false),
        ScalarKind::String => ("LString", Some("STRING"), true),
        ScalarKind::Bytes => ("LBytes", Some("BYTES"), true),
        ScalarKind::Float32 => ("LFloat32", Some("FLOAT32"), false),
        ScalarKind::Float64 => ("LFloat64", Some("FLOAT64"), false),
        ScalarKind::Duration => ("LDuration", Some("DURATION"), false),
        ScalarKind::BigInt => ("LBigInt", Some("BIG_INT"), true),
        ScalarKind::Decimal => ("LDecimal", Some("DECIMAL"), true),
        ScalarKind::Json => ("LJson", Some("JSON"), true),
        ScalarKind::Regex => ("learnwy.app.std.LRegex", Some("REGEX"), true),
    };
    Some(Scalar {
        target,
        witness,
        owned,
    })
}

#[derive(Clone, Copy)]
pub(super) struct Sum {
    pub child: TypeId,
    pub owner: &'static str,
    pub observation: &'static str,
    pub witness: &'static str,
    pub empty: &'static str,
    pub payload: &'static str,
}

pub(super) fn sum(shape: &TypeShape) -> Option<Sum> {
    let (child, owner, observation, witness, empty, payload) = match *shape {
        TypeShape::Option(child) => (child, "LOwnedOption", "LOption", "option", "None", "some"),
        TypeShape::Presence(child) => (
            child,
            "LOwnedPresence",
            "LPresence",
            "presence",
            "Absent",
            "present",
        ),
        TypeShape::Nullable(child) => (
            child,
            "LOwnedNullable",
            "LNullable",
            "nullable",
            "Null",
            "value",
        ),
        _ => return None,
    };
    Some(Sum {
        child,
        owner,
        observation,
        witness,
        empty,
        payload,
    })
}

#[derive(Clone, Copy)]
pub(super) struct Aggregate {
    pub owner: &'static str,
    pub witness: &'static str,
    pub children: [Option<TypeId>; 2],
}

pub(super) fn aggregate(shape: &TypeShape) -> Option<Aggregate> {
    let (owner, witness, first, second) = if let Some(sum) = sum(shape) {
        (sum.owner, sum.witness, sum.child, None)
    } else {
        match shape {
            TypeShape::Result { ok, error } => ("LOwnedResult", "result", *ok, Some(*error)),
            TypeShape::Outcome { success, error } => {
                ("LOwnedOutcome", "outcome", *success, Some(*error))
            }
            TypeShape::Tuple(items) => {
                let [first, second] = items.as_slice() else {
                    return None;
                };
                ("LTuple2", "tuple2", *first, Some(*second))
            }
            TypeShape::Map { key, value } => ("LMap", "map", *key, Some(*value)),
            TypeShape::Set(element) => ("LSet", "set", *element, None),
            TypeShape::List(element) => ("LList", "list", *element, None),
            _ => return None,
        }
    };
    Some(Aggregate {
        owner,
        witness,
        children: [Some(first), second],
    })
}

pub(super) fn key(shape: &TypeShape) -> Option<TypeId> {
    match shape {
        TypeShape::Map { key, .. } | TypeShape::Set(key) => Some(*key),
        _ => None,
    }
}

fn scalar_key_supported(shape: &TypeShape) -> bool {
    matches!(shape, TypeShape::Scalar(kind) if *kind != ScalarKind::Regex)
}

pub(super) const ARRAY_ARITY: u64 = 16;

pub(super) fn owned(shape: &TypeShape) -> bool {
    match shape {
        TypeShape::Scalar(kind) => scalar(*kind).is_some_and(|scalar| scalar.owned),
        _ => {
            aggregate(shape).is_some()
                || matches!(shape, TypeShape::Array { .. } | TypeShape::Callable(_))
        }
    }
}

pub(super) fn ty(out: &mut Text, id: TypeId, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("T", k)?;
    out.unsigned(u64::from(id.0), k)
}

pub(super) fn find<'a>(
    nodes: &'a [TypeNode],
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a TypeNode, E> {
    k.find(nodes, &id, |node| &node.id)?
        .ok_or(E::MissingReference)
}

pub(super) fn option_for(
    nodes: &[TypeNode],
    value: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<TypeId>, E> {
    for node in nodes {
        k.unit()?;
        if matches!(node.shape, TypeShape::Option(element) if element == value) {
            return Ok(Some(node.id));
        }
    }
    Ok(None)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WitnessUse {
    Value,
    Key,
    Equality,
    Order,
}

pub(super) fn witness_supported(
    nodes: &[TypeNode],
    id: TypeId,
    _depth: usize,
    usage: WitnessUse,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    k.admit_items(1)?;
    let mut pending = Vec::new();
    pending.try_reserve(1).map_err(|_| E::Limit)?;
    pending.push((id, usage));
    let mut visited = Vec::new();
    while let Some((id, usage)) = pending.pop() {
        k.unit()?;
        let mut seen = false;
        for entry in &visited {
            k.unit()?;
            if *entry == (id, usage) {
                seen = true;
                break;
            }
        }
        if seen {
            continue;
        }
        k.admit_items(1)?;
        visited.try_reserve(1).map_err(|_| E::Limit)?;
        visited.push((id, usage));
        let node = find(nodes, id, k)?;
        if let TypeShape::Scalar(kind) = node.shape {
            let supported = match usage {
                WitnessUse::Value => scalar(kind).and_then(|scalar| scalar.witness).is_some(),
                WitnessUse::Key => scalar_key_supported(&node.shape),
                WitnessUse::Equality => scalar_key_supported(&node.shape),
                WitnessUse::Order => !matches!(kind, ScalarKind::Regex | ScalarKind::Json),
            };
            if !supported {
                return Ok(false);
            }
            continue;
        }
        let Some(aggregate) = aggregate(&node.shape) else {
            return Ok(false);
        };
        if usage == WitnessUse::Order && key(&node.shape).is_some() {
            return Ok(false);
        }
        for (index, child) in aggregate.children.into_iter().flatten().enumerate() {
            let child_use = if index == 0 && key(&node.shape).is_some() {
                WitnessUse::Key
            } else {
                usage
            };
            k.admit_items(1)?;
            pending.try_reserve(1).map_err(|_| E::Limit)?;
            pending.push((child, child_use));
        }
    }
    Ok(true)
}

pub(super) fn witness(
    out: &mut Text,
    nodes: &[TypeNode],
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    enum Part {
        Type(TypeId),
        Text(&'static str),
    }
    k.admit_items(1)?;
    let mut pending = Vec::new();
    pending.try_reserve(1).map_err(|_| E::Limit)?;
    pending.push(Part::Type(id));
    let mut needs_nullable = false;
    while let Some(part) = pending.pop() {
        k.unit()?;
        let id = match part {
            Part::Text(text) => {
                out.push(text, k)?;
                continue;
            }
            Part::Type(id) => id,
        };
        let node = find(nodes, id, k)?;
        if let TypeShape::Scalar(kind) = node.shape {
            out.push("ValueWitness.", k)?;
            out.push(
                scalar(kind)
                    .and_then(|scalar| scalar.witness)
                    .ok_or(E::HelperMismatch)?,
                k,
            )?;
            continue;
        }
        let aggregate = aggregate(&node.shape).ok_or(E::HelperMismatch)?;
        if aggregate.witness == "nullable" {
            needs_nullable = true;
            out.push("requiredNullableWitness", k)?;
        } else {
            out.push("ValueWitness.", k)?;
            out.push(aggregate.witness, k)?;
        }
        out.push("(", k)?;
        k.admit_items(4)?;
        pending.try_reserve(4).map_err(|_| E::Limit)?;
        pending.push(Part::Text(")"));
        if let Some(second) = aggregate.children[1] {
            pending.push(Part::Type(second));
            pending.push(Part::Text(", "));
        }
        if let Some(first) = aggregate.children[0] {
            pending.push(Part::Type(first));
        }
    }
    Ok(needs_nullable)
}
