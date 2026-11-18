//! Compile-time protocol closure over the original graph; runtime values use the SDK witnesses.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Protocol {
    Equal,
    Key,
    Order,
}

pub(super) fn supports(
    nodes: &[TypeNode],
    id: TypeId,
    protocol: Protocol,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let mut pending = Vec::new();
    let mut seen = Vec::new();
    push(&mut pending, (id, protocol), k)?;
    while let Some((id, protocol)) = pending.pop() {
        k.unit()?;
        let mut found = false;
        for item in &seen {
            k.unit()?;
            if *item == (id, protocol) {
                found = true;
                break;
            }
        }
        if found {
            continue;
        }
        push(&mut seen, (id, protocol), k)?;
        let node = shape::find(nodes, id, k)?;
        match &node.shape {
            TypeShape::Scalar(kind) => {
                if *kind == ScalarKind::Regex
                    || protocol == Protocol::Order && *kind == ScalarKind::Json
                {
                    return Ok(false);
                }
            }
            TypeShape::Tuple(items) => {
                for child in items {
                    push(&mut pending, (*child, protocol), k)?;
                }
            }
            TypeShape::Array { element, .. }
            | TypeShape::List(element)
            | TypeShape::Option(element)
            | TypeShape::Presence(element)
            | TypeShape::Nullable(element)
            | TypeShape::Range(element) => push(&mut pending, (*element, protocol), k)?,
            TypeShape::Result { ok, error } | TypeShape::Outcome { success: ok, error } => {
                push(&mut pending, (*ok, protocol), k)?;
                push(&mut pending, (*error, protocol), k)?;
            }
            TypeShape::Map { key, value } => {
                if protocol == Protocol::Order {
                    return Ok(false);
                }
                push(&mut pending, (*key, Protocol::Key), k)?;
                push(&mut pending, (*value, protocol), k)?;
            }
            TypeShape::Set(element) => {
                if protocol == Protocol::Order {
                    return Ok(false);
                }
                push(&mut pending, (*element, Protocol::Key), k)?;
            }
            TypeShape::Record { fields, .. } => {
                if !derived(node, protocol, k)? {
                    return Ok(false);
                }
                for field in fields {
                    push(&mut pending, (field.ty, protocol), k)?;
                }
            }
            TypeShape::Enum { .. } => {
                if !derived(node, protocol, k)? {
                    return Ok(false);
                }
            }
            TypeShape::Union { cases, .. } => {
                if !derived(node, protocol, k)? {
                    return Ok(false);
                }
                for case in cases {
                    k.unit()?;
                    for field in &case.fields {
                        push(&mut pending, (field.ty, protocol), k)?;
                    }
                }
            }
            TypeShape::Newtype { underlying, .. } => {
                if !derived(node, protocol, k)? {
                    return Ok(false);
                }
                push(&mut pending, (*underlying, protocol), k)?;
            }
            _ => return Ok(false),
        }
    }
    Ok(true)
}

fn derived(node: &TypeNode, protocol: Protocol, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    for derive in &node.derives {
        k.unit()?;
        let allowed: &[&str] = match protocol {
            Protocol::Equal => &["Eq", "Hash", "Ord"],
            Protocol::Key => &["Hash"],
            Protocol::Order => &["Ord"],
        };
        for expected in allowed {
            if k.compare_bytes(derive.protocol.as_bytes(), expected.as_bytes())?
                .is_eq()
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn push(
    values: &mut Vec<(TypeId, Protocol)>,
    value: (TypeId, Protocol),
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.admit_items(1)?;
    values.try_reserve(1).map_err(|_| E::Limit)?;
    values.push(value);
    Ok(())
}
