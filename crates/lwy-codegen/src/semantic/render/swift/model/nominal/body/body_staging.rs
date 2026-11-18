//! Typed staging declarations backed by the registered construction owners.
use super::*;

pub(in crate::semantic::render::swift::model::nominal) fn supported(shape: Shape<'_>) -> bool {
    product::fields(shape).is_some()
        || sequence::supported(shape)
        || matches!(shape, Shape::Record { .. })
}

fn stage_type(
    model: &Model<'_>,
    n: &Node<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if matches!(n.shape, Shape::Record { .. }) {
        out.push("CoreSourceNominalConstruction<", k)?;
        marker(n.id, out, k)?;
    } else {
        out.push("CoreSourceConstruction<", k)?;
        if matches!(n.shape, Shape::Array { .. }) || product::fields(n.shape).is_some() {
            token("LwySourceItem", n.id, out, k)?;
        } else {
            representation::value(model, n.id, representation::Position::Value, out, k)?;
        }
    }
    out.push(">", k)
}

pub(in crate::semantic::render::swift::model::nominal) fn emit(
    model: &Model<'_>,
    n: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !supported(n.shape) {
        return Ok(());
    }
    let start = out.position();
    out.push("    internal typealias ", k)?;
    token("LwySourceStage", n.id, out, k)?;
    out.push(" = ", k)?;
    stage_type(model, n, out, k)?;
    out.push("\n", k)?;
    marks.glue(n.origin, start, out, k)?;
    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceOpen", n.id, out, k)?;
    out.push("(_ count: UInt64, updating: Bool) throws -> ", k)?;
    token("LwySourceStage", n.id, out, k)?;
    out.push(" {\n", k)?;
    if matches!(n.shape, Shape::Record { .. }) {
        out.push("        if updating { return try ", k)?;
        token("d", n.id, out, k)?;
        out.push(".openUpdate() }\n", k)?;
    }
    out.push("        return try ", k)?;
    match n.shape {
        Shape::Record { .. } => {
            token("d", n.id, out, k)?;
            out.push(".openConstruction()", k)?;
        }
        Shape::Tuple(fields) => {
            token(
                if fields.len() == 2 {
                    "openSequence"
                } else {
                    "openProduct"
                },
                n.id,
                out,
                k,
            )?;
            out.push("()", k)?;
        }
        _ => {
            token("openSequence", n.id, out, k)?;
            out.push("(count)", k)?;
        }
    }
    out.push("\n    }\n", k)?;
    marks.glue(n.origin, start, out, k)?;
    if let Shape::Record { fields, .. } = n.shape {
        record(n, fields, model, marks, out, k)?;
    }
    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceFinish", n.id, out, k)?;
    out.push("(_ stage: ", k)?;
    token("LwySourceStage", n.id, out, k)?;
    out.push(") throws -> ", k)?;
    token("LwySourceItem", n.id, out, k)?;
    out.push(" {\n", k)?;
    if matches!(n.shape, Shape::Array { .. }) || product::fields(n.shape).is_some() {
        out.push("        return try stage.finish()\n", k)?;
    } else {
        out.push("        let value = try stage.finish()\n        defer { try? value.release() }\n        return try ", k)?;
        match n.shape {
            Shape::Record { .. } => out.push("value.value()\n", k)?,
            Shape::List(_) => out.push("collections.listValue(value)\n", k)?,
            _ => out.push("collections.pairValue(value)\n", k)?,
        }
    }
    out.push("    }\n", k)?;
    marks.glue(n.origin, start, out, k)
}

fn record(
    n: &Node<'_>,
    fields: Fields<'_>,
    model: &Model<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceBase", n.id, out, k)?;
    out.push("(_ stage: ", k)?;
    token("LwySourceStage", n.id, out, k)?;
    out.push(", _ item: ", k)?;
    token("LwySourceItem", n.id, out, k)?;
    out.push(") throws {\n        let base = try ", k)?;
    token("d", n.id, out, k)?;
    out.push(".witness.adopt(item)\n        defer { try? base.release() }\n        try stage.stageBase(base)\n    }\n", k)?;
    marks.glue(n.origin, start, out, k)?;
    for (index, field) in fields.iter().enumerate() {
        k.unit()?;
        let start = out.position();
        out.push("    internal func ", k)?;
        members::name("sourceField", n.id, None, index, out, k)?;
        out.push("(_ stage: ", k)?;
        token("LwySourceStage", n.id, out, k)?;
        out.push(", _ value: CoreItem<", k)?;
        ty(model, field.ty, out, k)?;
        out.push(">) throws { try stage.", k)?;
        out.push(
            if field.optional {
                "stagePresent("
            } else {
                "stage("
            },
            k,
        )?;
        members::name("m", n.id, None, index, out, k)?;
        out.push(", value) }\n", k)?;
        marks.glue(n.origin, start, out, k)?;
    }
    Ok(())
}
