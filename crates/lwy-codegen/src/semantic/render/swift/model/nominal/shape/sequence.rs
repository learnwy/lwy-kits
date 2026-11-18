//! Use the registered element witness and preserve the existing pair/List/Array owners.
use super::*;

pub(in crate::semantic::render::swift::model::nominal) fn supported(shape: Shape<'_>) -> bool {
    matches!(shape, Shape::List(_) | Shape::Array { .. })
        || matches!(shape, Shape::Tuple(fields) if fields.len() == 2)
}

pub(in crate::semantic::render::swift::model::nominal) fn declaration(
    model: &Model<'_>,
    id: Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("    private let ", k)?;
    token("t", id, out, k)?;
    out.push(": CoreNominalType<", k)?;
    representation::value(model, id, representation::Position::Item, out, k)?;
    out.push(">\n", k)
}

pub(in crate::semantic::render::swift::model::nominal) fn retain(
    id: Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("            self.", k)?;
    token("t", id, out, k)?;
    out.push(" = ", k)?;
    token("t", id, out, k)?;
    out.push("\n", k)
}

pub(in crate::semantic::render::swift::model::nominal) fn methods(
    model: &Model<'_>,
    node: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let (method, counted, array) = match node.shape {
        Shape::Tuple(fields) if fields.len() == 2 => ("openPair", false, false),
        Shape::List(_) => ("openList", true, false),
        Shape::Array { .. } => ("openArray", true, true),
        _ => return Err(E::ProjectionMismatch),
    };
    let start = out.position();
    out.push("    internal func ", k)?;
    token("openSequence", node.id, out, k)?;
    out.push(if counted { "(_ count: UInt64)" } else { "()" }, k)?;
    out.push(" throws -> ", k)?;
    stage_type(model, node.id, array, out, k)?;
    out.push(" { try registry.", k)?;
    out.push(method, k)?;
    out.push("(", k)?;
    token("t", node.id, out, k)?;
    if counted {
        out.push(", count: count", k)?;
    }
    out.push(") }\n", k)?;
    marks.glue(node.origin, start, out, k)?;
    if array {
        let start = out.position();
        out.push("    internal func ", k)?;
        token("finishSequence", node.id, out, k)?;
        out.push("(_ construction: ", k)?;
        stage_type(model, node.id, true, out, k)?;
        out.push(") throws -> ", k)?;
        crate::semantic::render::swift::model::array::value_name(node.id, out, k)?;
        out.push(" {\n        let item = try construction.finish()\n        defer { try? item.release() }\n        return try ", k)?;
        crate::semantic::render::swift::model::array::value_name(node.id, out, k)?;
        out.push(".adopt(item, using: collections)\n    }\n", k)?;
        marks.glue(node.origin, start, out, k)?;
    }
    Ok(())
}

fn stage_type(
    model: &Model<'_>,
    id: Id,
    array: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("CoreSourceConstruction<", k)?;
    if array {
        out.push("CoreItem<", k)?;
        representation::value(model, id, representation::Position::Item, out, k)?;
        out.push(">", k)?;
    } else {
        representation::value(model, id, representation::Position::Value, out, k)?;
    }
    out.push(">", k)
}
