//! Public constructors respect case/member privacy and explicit independent leases.
use super::*;

pub(in crate::semantic::render::swift::model::nominal) fn source(
    model: &Model<'_>,
    n: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = out.position();
    out.push("    public func ", k)?;
    token("witness", n.id, out, k)?;
    out.push("() -> CoreNominalWitness<", k)?;
    marker(n.id, out, k)?;
    out.push("> { ", k)?;
    token("d", n.id, out, k)?;
    out.push(".witness }\n", k)?;
    marks.glue(n.origin, start, out, k)?;
    match n.shape {
        Shape::Record { fields, .. } => {
            make(model, n, None, fields, Visibility::Public, marks, out, k)?
        }
        Shape::Newtype { underlying, .. } => make(
            model,
            n,
            None,
            Fields::One(Field {
                name: "value",
                wire_name: "value",
                ty: underlying,
                optional: false,
                visibility: Visibility::Private,
                origin: n.origin,
            }),
            Visibility::Private,
            marks,
            out,
            k,
        )?,
        Shape::Enum { cases, .. } => {
            for (i, c) in cases.iter().enumerate() {
                k.unit()?;
                make(
                    model,
                    n,
                    Some(i),
                    Fields::empty(),
                    c.constructor_visibility,
                    marks,
                    out,
                    k,
                )?;
            }
        }
        Shape::Union { cases, .. } => {
            for (i, c) in cases.iter().enumerate() {
                k.unit()?;
                make(
                    model,
                    n,
                    Some(i),
                    c.fields,
                    c.constructor_visibility,
                    marks,
                    out,
                    k,
                )?;
            }
        }
        _ => return Err(E::ProjectionMismatch),
    }
    members::fields(n, |case, index, field| {
        k.unit()?;
        let start = out.position();
        accessor(model, n, case, index, field, false, out, k)?;
        marks.glue(field.origin, start, out, k)?;
        let start = out.position();
        accessor(model, n, case, index, field, true, out, k)?;
        marks.glue(field.origin, start, out, k)
    })?;
    members::cases(n, |index, _, _, _| {
        k.unit()?;
        let start = out.position();
        out.push("    public func ", k)?;
        members::name("matches", n.id, None, index, out, k)?;
        out.push("(_ value: ", k)?;
        representation::value(model, n.id, representation::Position::Value, out, k)?;
        out.push(") throws -> Bool { try ", k)?;
        token("d", n.id, out, k)?;
        out.push(".witness.matches(value.root, variant: ", k)?;
        members::name("c", n.id, None, index, out, k)?;
        out.push(") }\n", k)?;
        marks.glue(n.origin, start, out, k)
    })
}
fn access(v: Visibility, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push(
        if v == Visibility::Public {
            "    public func "
        } else {
            "    internal func "
        },
        k,
    )
}
fn make(
    model: &Model<'_>,
    n: &Node<'_>,
    case: Option<usize>,
    fields: Fields<'_>,
    visibility: Visibility,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = out.position();
    // A record with a private field has no external all-field constructor.
    let mut public = visibility == Visibility::Public;
    for field in fields.iter() {
        k.unit()?;
        public &= field.visibility == Visibility::Public;
    }
    access(
        if public {
            Visibility::Public
        } else {
            Visibility::Private
        },
        out,
        k,
    )?;
    members::name("make", n.id, case, 0, out, k)?;
    out.push("(", k)?;
    for (i, field) in fields.iter().enumerate() {
        k.unit()?;
        if i != 0 {
            out.push(", ", k)?;
        }
        out.push("_ ", k)?;
        out.push("v", k)?;
        out.unsigned(i as u64, k)?;
        out.push(": ", k)?;
        let field_start = out.position();
        conversion::value_type(model, &field, out, k)?;
        marks.declaration(field.origin, field_start, out, k)?;
    }
    out.push(") throws -> ", k)?;
    representation::value(model, n.id, representation::Position::Value, out, k)?;
    out.push(" {\n", k)?;
    out.push("        let construction = try ", k)?;
    token("d", n.id, out, k)?;
    out.push(".openConstruction(", k)?;
    if let Some(case) = case {
        out.push("variant: ", k)?;
        members::name("c", n.id, None, case, out, k)?;
    }
    out.push(")\n        defer { construction.abandon() }\n", k)?;
    for (i, field) in fields.iter().enumerate() {
        k.unit()?;
        let field_start = out.position();
        let variable = crate::semantic::render::swift::foundation::text::string(k, |out, k| {
            out.push("v", k)?;
            out.unsigned(i as u64, k)
        })?;
        let borrowed = conversion::borrowed(model, &field, k)?;
        out.push("        do {\n", k)?;
        conversion::validate_pack(model, &field, &variable, out, k)?;
        out.push(
            if borrowed {
                "            let item = "
            } else {
                "            let item = try "
            },
            k,
        )?;
        conversion::expression(model, &field, &variable, true, out, k)?;
        out.push("\n", k)?;
        if !borrowed {
            out.push("            defer { try? item.release() }\n", k)?;
        }
        out.push("            try construction.stage(", k)?;
        members::name("m", n.id, case, i, out, k)?;
        out.push(", item)\n        }\n", k)?;
        marks.glue(field.origin, field_start, out, k)?;
    }
    out.push(
        "        let root = try construction.finish()\n        return ",
        k,
    )?;
    value::name(n.id, out, k)?;
    out.push("(self, root)\n    }\n", k)?;
    marks.glue(n.origin, start, out, k)
}
fn accessor(
    model: &Model<'_>,
    n: &Node<'_>,
    case: Option<usize>,
    index: usize,
    field: &Field<'_>,
    update: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    access(field.visibility, out, k)?;
    members::name(
        if update { "update" } else { "project" },
        n.id,
        case,
        index,
        out,
        k,
    )?;
    out.push("(_ value: ", k)?;
    representation::value(model, n.id, representation::Position::Value, out, k)?;
    if update {
        out.push(", _ replacement: ", k)?;
        conversion::value_type(model, &field, out, k)?;
    }
    out.push(") throws -> ", k)?;
    if update {
        representation::value(model, n.id, representation::Position::Value, out, k)?;
    } else {
        conversion::value_type(model, &field, out, k)?;
    }
    out.push(" {\n", k)?;
    let borrowed = update && conversion::borrowed(model, field, k)?;
    if update {
        out.push("        try ", k)?;
        token("d", n.id, out, k)?;
        out.push(".witness.validate(value.root)\n", k)?;
        conversion::validate_pack(model, field, "replacement", out, k)?;
        out.push(
            if borrowed {
                "        let item = "
            } else {
                "        let item = try "
            },
            k,
        )?;
        conversion::expression(model, &field, "replacement", true, out, k)?;
    } else {
        out.push("        let item = try ", k)?;
        token("d", n.id, out, k)?;
        out.push(".project(value.root, member: ", k)?;
        members::name("m", n.id, case, index, out, k)?;
        out.push(")", k)?;
    }
    out.push("\n", k)?;
    if !borrowed {
        out.push("        defer { try? item.release() }\n", k)?;
    }
    out.push("        return try ", k)?;
    if update {
        value::name(n.id, out, k)?;
        out.push("(self, ", k)?;
        token("d", n.id, out, k)?;
        out.push(".update(value.root, member: ", k)?;
        members::name("m", n.id, case, index, out, k)?;
        out.push(", to: item))", k)?;
    } else {
        conversion::expression(model, &field, "item", false, out, k)?;
    }
    out.push("\n    }\n", k)
}
