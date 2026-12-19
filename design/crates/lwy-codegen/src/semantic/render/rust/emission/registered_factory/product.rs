use super::{Constructor, Form};
use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(in crate::semantic::render::rust) fn fields<'a>(
    c: &Constructor<'a>,
) -> Result<&'a [RenderedField], E> {
    match &c.node.shape {
        TypeShape::Record { fields, .. } => Ok(fields),
        TypeShape::Union { cases, .. } => Ok(&cases[c.case].fields),
        _ => Err(E::GraphInvalid),
    }
}
pub(super) fn legacy_patch(
    r: &TypeEmissionRequest,
    f: &[RenderedField],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if f.len() != 3 || f[0].optional || !f[1].optional || !f[2].optional {
        return Ok(false);
    }
    let TypeShape::Nullable(t) = rep::node(r, f[1].ty, k)?.shape else {
        return Ok(false);
    };
    Ok(matches!(
        rep::node(r, f[0].ty, k)?.shape,
        TypeShape::Scalar(ScalarKind::UInt64)
    ) && matches!(
        rep::node(r, t, k)?.shape,
        TypeShape::Scalar(ScalarKind::String)
    ) && matches!(
        rep::node(r, f[2].ty, k)?.shape,
        TypeShape::Scalar(ScalarKind::Json)
    ))
}
// General product leaves retain exact typed roots. The existing Patch scalar
// overload keeps its explicit ingress adapter after opening typed staging.
pub(super) fn arguments(
    r: &TypeEmissionRequest,
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for f in fields(c)? {
        o.push("ArgumentProduct<Value<", k)?;
        rep::field_kind(r, f, o, k)?;
        o.push(">, ", k)?;
    }
    o.push("EmptyArgs", k)?;
    for _ in fields(c)? {
        o.push(">", k)?;
    }
    Ok(())
}
pub(super) fn descriptor(
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for f in fields(c)? {
        o.push("ArgumentDescriptor::Pair(&ArgumentDescriptor::Value(", k)?;
        o.literal(&names::ty(f.ty, k)?, k)?;
        o.push("), &", k)?;
    }
    o.push("ArgumentDescriptor::Empty", k)?;
    for _ in fields(c)? {
        o.push(")", k)?;
    }
    Ok(())
}
pub(super) fn parameters(
    r: &TypeEmissionRequest,
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for (i, f) in fields(c)?.iter().enumerate() {
        o.push(", a", k)?;
        o.unsigned(i as u64, k)?;
        o.push(": &Value<", k)?;
        rep::field_kind(r, f, o, k)?;
        o.push(">", k)?;
    }
    Ok(())
}
pub(super) fn flat_arguments(
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for (i, _) in fields(c)?.iter().enumerate() {
        o.push(", a", k)?;
        o.unsigned(i as u64, k)?;
    }
    Ok(())
}
pub(super) fn unpack(c: &Constructor<'_>, o: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    for (i, _) in fields(c)?.iter().enumerate() {
        o.push(", args", k)?;
        for _ in 0..i {
            o.push(".tail()", k)?;
        }
        o.push(".head()", k)?;
    }
    Ok(())
}
pub(super) fn bind_arguments(
    r: &TypeEmissionRequest,
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    o.push("empty_args();\n", k)?;
    // Build the recursive product from its empty tail, preserving field order.
    for (i, f) in fields(c)?.iter().enumerate().rev() {
        o.push("let head = b.value_args(&definitions.s", k)?;
        o.unsigned(u64::from(rep::field_reference(r, f, k)?.0), k)?;
        o.push(", ", k)?;
        o.literal(&names::ty(f.ty, k)?, k)?;
        o.push(")?;\nlet a_", k)?;
        o.push(&c.name, k)?;
        o.push(" = b.pair_args(head, a_", k)?;
        o.push(&c.name, k)?;
        o.push(", ", k)?;
        let suffix = &fields(c)?[i..];
        for f in suffix {
            o.push("ArgumentDescriptor::Pair(&ArgumentDescriptor::Value(", k)?;
            o.literal(&names::ty(f.ty, k)?, k)?;
            o.push("), &", k)?;
        }
        o.push("ArgumentDescriptor::Empty", k)?;
        for _ in suffix {
            o.push(")", k)?;
        }
        o.push(")?", k)?;
        if i > 0 {
            o.push(";\n", k)?;
        }
    }
    Ok(())
}
pub(super) fn construct(
    r: &TypeEmissionRequest,
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    o.push("d.port.make_with(c, |port, work, store| {\n", k)?;
    o.push("let mut arguments = match port.owning_arguments(work) { Call::Completed(Ok(v)) => v, Call::Completed(Err(e)) => return Call::Completed(Err(e)), Call::Halted(s) => return Call::Halted(s) };\n", k)?;
    if matches!(c.form, Form::Patch) {
        o.push("let a0 = match store.integer(work, &d.definitions.s", k)?;
        let TypeShape::Record { fields, .. } = &c.node.shape else {
            return Err(E::GraphInvalid);
        };
        o.unsigned(u64::from(fields[0].ty.0), k)?;
        o.push(", a0) { Call::Completed(Ok(v)) => v, Call::Completed(Err(e)) => return Call::Completed(Err(e)), Call::Halted(s) => return Call::Halted(s) };\n", k)?;
    } else {
        o.push("let _ = store;\n", k)?;
    }
    for (i, _) in fields(c)?.iter().enumerate() {
        o.push(
            if matches!(c.form, Form::Patch) && i == 0 {
                "match arguments.set_owned(work, &d.definitions."
            } else {
                "match arguments.set(work, &d.definitions."
            },
            k,
        )?;
        if matches!(c.node.shape, TypeShape::Union { .. })
            && crate::semantic::render::rust::nominal::union::general(r, c.node, c.case, k)?
        {
            crate::semantic::render::rust::nominal::union::member("u", c.node.id, c.case, i, o, k)?;
        } else {
            o.push("f", k)?;
            o.unsigned(u64::from(c.node.id.0), k)?;
            o.push("_", k)?;
            o.unsigned(i as u64, k)?;
        }
        o.push(", ", k)?;
        o.push("a", k)?;
        o.unsigned(i as u64, k)?;
        o.push(") { Call::Completed(Ok(())) => {}, Call::Completed(Err(e)) => { arguments.retire(); return Call::Completed(Err(e)); }, Call::Halted(s) => { arguments.retire(); return Call::Halted(s); } };\n", k)?;
    }
    o.push("arguments.make(work) }).map(|call| call.map(|inner| ", k)?;
    o.push(&names::ty(c.node.id, k)?, k)?;
    o.push(" { inner }))\n", k)
}
