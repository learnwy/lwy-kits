//! Register finite identities and only their real descriptor dependency closure.
use super::*;

pub(super) fn source(
    model: &Model<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let needed = needed(model, k)?;
    k.admit_items(model.len() as u64)?;
    let mut done = Vec::new();
    done.try_reserve_exact(model.len()).map_err(|_| E::Limit)?;
    for _ in 0..model.len() {
        k.unit()?;
        done.push(false);
    }
    let mut remaining = 0;
    for needed in &needed {
        k.unit()?;
        if *needed {
            remaining += 1;
        }
    }
    while remaining != 0 {
        k.unit()?;
        let before = remaining;
        for id in model.ids() {
            k.unit()?;
            if model.canonical(id) != id {
                continue;
            }
            let index = model.index(id, k)?;
            if !needed[index] || done[index] {
                continue;
            }
            let n = model.get(id, k)?;
            if !ready(model, n, &done, k)? {
                continue;
            }
            let start = out.position();
            if let Some(identity) = n.shape.identity() {
                out.push("            let ", k)?;
                token("d", n.id, out, k)?;
                out.push(" = try r.declare(", k)?;
                marker(n.id, out, k)?;
                out.push(".self, identity: ", k)?;
                super::identity::source(model, identity, out, k)?;
                out.push(
                    if matches!(n.shape, Shape::Newtype { .. }) {
                        ", construction: .ownerModule"
                    } else {
                        ", construction: .public"
                    },
                    k,
                )?;
                out.push(", derives: [], origin: CoreNominalOrigin(id: ", k)?;
                out.unsigned(n.origin.0, k)?;
                out.push(")", k)?;
                if let Shape::Union { tag, .. } = n.shape {
                    out.push(", tagKey: ", k)?;
                    super::identity::bytes(tag, out, k)?;
                }
                out.push(")\n            let ", k)?;
                token("t", n.id, out, k)?;
                out.push(" = ", k)?;
                token("d", n.id, out, k)?;
                out.push(".witness.type\n", k)?;
            } else {
                out.push("            let ", k)?;
                token("t", n.id, out, k)?;
                out.push(" = try r.", k)?;
                expression(model, n, out, k)?;
                out.push("\n", k)?;
            }
            marks.glue(n.origin, start, out, k)?;
            done[index] = true;
            remaining -= 1;
        }
        if remaining == before {
            return Err(E::ProjectionMismatch);
        }
    }
    Ok(())
}
fn needed(model: &Model<'_>, k: &mut Kernel<'_, '_>) -> Result<Vec<bool>, E> {
    k.admit_items(model.len() as u64)?;
    let mut needed = Vec::new();
    needed
        .try_reserve_exact(model.len())
        .map_err(|_| E::Limit)?;
    for _ in 0..model.len() {
        k.unit()?;
        needed.push(false);
    }
    for id in model.ids() {
        k.unit()?;
        let n = model.get(id, k)?;
        if n.shape.identity().is_some()
            || super::product::fields(n.shape).is_some()
            || super::sequence::supported(n.shape)
            || matches!(n.shape, Shape::Callable(_))
        {
            needed[model.index(n.id, k)?] = true;
        }
    }
    loop {
        let mut changed = false;
        for id in model.ids() {
            k.unit()?;
            if model.canonical(id) != id || !needed[model.index(id, k)?] {
                continue;
            }
            let n = model.get(id, k)?;
            let mut mark = |reference: Reference<'_>| -> Result<(), E> {
                let index = model.index(model.resolve(reference, k)?, k)?;
                if !needed[index] {
                    needed[index] = true;
                    changed = true;
                }
                Ok(())
            };
            dependencies(n, true, &mut mark)?;
        }
        if !changed {
            return Ok(needed);
        }
    }
}
fn dependencies(
    n: Node<'_>,
    fields: bool,
    mut visit: impl FnMut(Reference<'_>) -> Result<(), E>,
) -> Result<(), E> {
    if let Some(identity) = n.shape.identity() {
        for reference in identity.type_arguments.iter() {
            visit(reference)?;
        }
        if fields {
            members::fields(&n, |_, _, f| visit(f.ty))?;
        }
    } else if let Shape::Tuple(refs) = n.shape {
        for reference in refs.iter() {
            visit(reference)?;
        }
    } else {
        for reference in n.shape.children().into_iter().flatten() {
            visit(reference)?;
        }
    }
    Ok(())
}
fn ready(model: &Model<'_>, n: Node<'_>, done: &[bool], k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    let mut ready = true;
    dependencies(n, false, |reference| {
        ready &= done[model.index(model.resolve(reference, k)?, k)?];
        Ok(())
    })?;
    Ok(ready)
}
fn expression(
    model: &Model<'_>,
    n: Node<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match n.shape {
        Shape::Scalar(kind) => out.push(
            match kind {
                ScalarKind::Bool => "bool()",
                ScalarKind::Unit => "unit()",
                ScalarKind::Never => "never()",
                ScalarKind::Int8 => "int8()",
                ScalarKind::Int16 => "int16()",
                ScalarKind::Int32 => "int32()",
                ScalarKind::Int64 => "int64()",
                ScalarKind::UInt8 => "uint8()",
                ScalarKind::UInt16 => "uint16()",
                ScalarKind::UInt32 => "uint32()",
                ScalarKind::UInt64 => "uint64()",
                ScalarKind::Float32 => "float32()",
                ScalarKind::Float64 => "float64()",
                ScalarKind::BigInt => "bigInt()",
                ScalarKind::Decimal => "decimal()",
                ScalarKind::Scalar => "scalar()",
                ScalarKind::String => "string()",
                ScalarKind::Bytes => "bytes()",
                ScalarKind::Duration => "duration()",
                ScalarKind::Json => "json()",
                ScalarKind::Regex => return Err(E::ProjectionMismatch),
            },
            k,
        ),
        Shape::Callable(_) => {
            out.push("sourceCallableType(", k)?;
            token("LwySourceCallableKey", n.id, out, k)?;
            out.push(".self, entry: ", k)?;
            if super::body_callable::supported(model, n.id, k)? {
                token("LwySourceEntry", n.id, out, k)?;
            } else {
                // The structural marker can appear in an uninhabited or unselected position.
                out.push("Never", k)?;
            }
            out.push(".self)", k)
        }
        Shape::Tuple(ids) if ids.len() == 0 => out.push("unit()", k),
        Shape::Tuple(ids) if ids.len() == 2 => {
            let mut ids = ids.iter();
            let a = ids.next().ok_or(E::MissingReference)?;
            let b = ids.next().ok_or(E::MissingReference)?;
            binary(model, "pair(", a, b, out, k)
        }
        Shape::Tuple(fields) => super::product::registration(model, n.id, fields, out, k),
        Shape::Result { ok, error } => binary(model, "result(", ok, error, out, k),
        Shape::Outcome { success, error } => binary(model, "outcome(", success, error, out, k),
        Shape::List(id) => unary(model, "list(", id, out, k),
        Shape::Option(id) => unary(model, "option(", id, out, k),
        Shape::Nullable(id) => unary(model, "nullable(", id, out, k),
        Shape::Presence(id) => unary(model, "presence(", id, out, k),
        Shape::Range(id) => unary(model, "range(", id, out, k),
        Shape::Array { element, length } => {
            out.push("array(", k)?;
            token("t", model.resolve(element, k)?, out, k)?;
            out.push(", length: ", k)?;
            out.unsigned(length, k)?;
            out.push(")", k)
        }
        _ => Err(E::ProjectionMismatch),
    }
}
fn unary(
    model: &Model<'_>,
    prefix: &str,
    id: Reference<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(prefix, k)?;
    token("t", model.resolve(id, k)?, out, k)?;
    out.push(")", k)
}
fn binary(
    model: &Model<'_>,
    prefix: &str,
    a: Reference<'_>,
    b: Reference<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(prefix, k)?;
    token("t", model.resolve(a, k)?, out, k)?;
    out.push(", ", k)?;
    token("t", model.resolve(b, k)?, out, k)?;
    out.push(")", k)
}
