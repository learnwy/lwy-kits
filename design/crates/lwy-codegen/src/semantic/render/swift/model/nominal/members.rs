//! Definition capabilities/member handles remain private to the generated owner.
use super::*;

pub(super) fn fields(
    n: &Node<'_>,
    mut f: impl FnMut(Option<usize>, usize, &Field<'_>) -> Result<(), E>,
) -> Result<(), E> {
    match n.shape {
        Shape::Record { fields, .. } => {
            for (i, field) in fields.iter().enumerate() {
                f(None, i, &field)?;
            }
        }
        Shape::Union { cases, .. } => {
            for (ci, case) in cases.iter().enumerate() {
                for (i, field) in case.fields.iter().enumerate() {
                    f(Some(ci), i, &field)?;
                }
            }
        }
        Shape::Newtype { underlying, .. } => f(
            None,
            0,
            &Field {
                name: "value",
                wire_name: "value",
                ty: underlying,
                optional: false,
                visibility: Visibility::Private,
                origin: n.origin,
            },
        )?,
        _ => {}
    }
    Ok(())
}
pub(in crate::semantic::render::swift) fn name(
    prefix: &str,
    id: Id,
    case: Option<usize>,
    index: usize,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    token(prefix, id, out, k)?;
    if let Some(case) = case {
        out.push("c", k)?;
        out.unsigned(case as u64, k)?;
    }
    out.push("_", k)?;
    out.unsigned(index as u64, k)
}
pub(super) fn field_type(
    model: &Model<'_>,
    field: &Field<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if field.optional {
        out.push("CorePresenceShape<", k)?;
    }
    ty(model, field.ty, out, k)?;
    if field.optional {
        out.push(">", k)?;
    }
    Ok(())
}
pub(super) fn declarations(
    model: &Model<'_>,
    n: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    cases(n, |i, _, _, _| {
        let start = out.position();
        out.push("    private let ", k)?;
        name("c", n.id, None, i, out, k)?;
        out.push(": CoreNominalCase<", k)?;
        marker(n.id, out, k)?;
        out.push(">\n", k)?;
        marks.declaration(n.origin, start, out, k)
    })?;
    fields(n, |case, i, field| {
        k.unit()?;
        let start = out.position();
        out.push("    private let ", k)?;
        name("m", n.id, case, i, out, k)?;
        out.push(": CoreNominalMember<", k)?;
        marker(n.id, out, k)?;
        out.push(", ", k)?;
        field_type(model, field, out, k)?;
        out.push(">\n", k)?;
        marks.declaration(field.origin, start, out, k)?;
        if field.optional || list_members::element(model, field, k)?.is_some() {
            let start = out.position();
            out.push("    private let ", k)?;
            name("a", n.id, case, i, out, k)?;
            out.push(": CoreNominalType<", k)?;
            field_type(model, field, out, k)?;
            out.push(">\n", k)?;
            marks.glue(field.origin, start, out, k)?;
        }
        Ok(())
    })
}
pub(super) fn cases(
    n: &Node<'_>,
    mut f: impl FnMut(usize, &str, &str, Visibility) -> Result<(), E>,
) -> Result<(), E> {
    match n.shape {
        Shape::Enum { cases, .. } => {
            for (i, c) in cases.iter().enumerate() {
                f(i, &c.name, &c.wire_name, c.constructor_visibility)?;
            }
        }
        Shape::Union { cases, .. } => {
            for (i, c) in cases.iter().enumerate() {
                f(i, &c.name, &c.tag, c.constructor_visibility)?;
            }
        }
        _ => {}
    }
    Ok(())
}
pub(super) fn registration(
    _model: &Model<'_>,
    n: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    cases(n, |i, name_, wire, access| {
        k.unit()?;
        let start = out.position();
        out.push("            let ", k)?;
        name("c", n.id, None, i, out, k)?;
        out.push(" = try ", k)?;
        token("d", n.id, out, k)?;
        out.push(".variant(", k)?;
        identity::info(name_, wire, access, false, n.origin, out, k)?;
        out.push(", construction: ", k)?;
        identity::visibility(access, out, k)?;
        out.push(")\n            self.", k)?;
        name("c", n.id, None, i, out, k)?;
        out.push(" = ", k)?;
        name("c", n.id, None, i, out, k)?;
        out.push("\n", k)?;
        marks.glue(n.origin, start, out, k)
    })?;
    fields(n, |case, i, field| {
        k.unit()?;
        let start = out.position();
        if field.optional {
            out.push("            let ", k)?;
            name("a", n.id, case, i, out, k)?;
            out.push(" = try r.presence(", k)?;
            token("t", _model.resolve(field.ty, k)?, out, k)?;
            out.push(")\n            self.", k)?;
            name("a", n.id, case, i, out, k)?;
            out.push(" = ", k)?;
            name("a", n.id, case, i, out, k)?;
            out.push("\n", k)?;
        }
        if list_members::element(_model, field, k)?.is_some() {
            out.push("            self.", k)?;
            name("a", n.id, case, i, out, k)?;
            out.push(" = ", k)?;
            token("t", _model.resolve(field.ty, k)?, out, k)?;
            out.push("\n", k)?;
        }
        out.push("            self.", k)?;
        name("m", n.id, case, i, out, k)?;
        out.push(" = try ", k)?;
        token("d", n.id, out, k)?;
        out.push(".field(", k)?;
        identity::info(
            &field.name,
            &field.wire_name,
            field.visibility,
            field.optional,
            field.origin,
            out,
            k,
        )?;
        out.push(", type: ", k)?;
        if field.optional {
            name("a", n.id, case, i, out, k)?;
        } else {
            token("t", _model.resolve(field.ty, k)?, out, k)?;
        }
        if let Some(case) = case {
            out.push(", in: ", k)?;
            name("c", n.id, None, case, out, k)?;
        }
        out.push(")\n", k)?;
        marks.glue(field.origin, start, out, k)
    })
}
