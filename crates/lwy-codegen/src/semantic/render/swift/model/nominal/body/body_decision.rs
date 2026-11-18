//! Typed decision ports on the existing original collection and value owners.
use super::*;

pub(in crate::semantic::render::swift::model::nominal) fn emit(
    model: &Model<'_>,
    node: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let id = node.id;
    match node.shape {
        Shape::Option(child) | Shape::Nullable(child) | Shape::Presence(child) => {
            unary(node, "sourceTag", "UInt8", "sourceSumTag", marks, out, k)?;
            project(
                model,
                node,
                "sourcePresent",
                child,
                "sourcePresent",
                marks,
                out,
                k,
            )?;
        }
        Shape::Result { ok, error } => {
            unary(node, "sourceTag", "UInt8", "sourceSumTag", marks, out, k)?;
            project(
                model,
                node,
                "sourceSuccess",
                ok,
                "sourceResultSuccess",
                marks,
                out,
                k,
            )?;
            project(
                model,
                node,
                "sourceError",
                error,
                "sourceResultError",
                marks,
                out,
                k,
            )?;
            let start = out.position();
            head(id, "sourceResult", out, k)?;
            out.push("(_ item: ", k)?;
            item(id, out, k)?;
            out.push(") throws -> CoreAttempt<", k)?;
            ty(model, ok, out, k)?;
            out.push(", ", k)?;
            ty(model, error, out, k)?;
            out.push("> { try collections.sourceResult(item) }\n", k)?;
            marks.glue(node.origin, start, out, k)?;
            let start = out.position();
            head(id, "sourceErr", out, k)?;
            out.push("(_ error: CoreItem<", k)?;
            ty(model, error, out, k)?;
            out.push(">) throws -> ", k)?;
            item(id, out, k)?;
            out.push(" { try collections.err(error, success: ", k)?;
            ty(model, ok, out, k)?;
            out.push(".self) }\n", k)?;
            marks.glue(node.origin, start, out, k)?;
        }
        Shape::Outcome { success, error } => {
            unary(node, "sourceTag", "UInt8", "sourceSumTag", marks, out, k)?;
            project(
                model,
                node,
                "sourceSuccess",
                success,
                "sourceOutcomeSuccess",
                marks,
                out,
                k,
            )?;
            project(
                model,
                node,
                "sourceError",
                error,
                "sourceOutcomeError",
                marks,
                out,
                k,
            )?;
        }
        Shape::Tuple(items) if items.len() == 2 => {
            let mut items = items.iter();
            let first = items.next().ok_or(E::MissingReference)?;
            let second = items.next().ok_or(E::MissingReference)?;
            project(
                model,
                node,
                "sourceFirst",
                first,
                "sourcePairFirst",
                marks,
                out,
                k,
            )?;
            project(
                model,
                node,
                "sourceSecond",
                second,
                "sourcePairSecond",
                marks,
                out,
                k,
            )?;
        }
        _ => {}
    }
    comparison::emit(model, node, marks, out, k)
}
mod comparison;

fn head(id: Id, name: &str, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("    internal func ", k)?;
    token(name, id, out, k)
}
fn item(id: Id, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    token("LwySourceItem", id, out, k)
}
fn unary(
    node: &Node<'_>,
    name: &str,
    result: &str,
    helper: &str,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = out.position();
    head(node.id, name, out, k)?;
    out.push("(_ item: ", k)?;
    item(node.id, out, k)?;
    out.push(") throws -> ", k)?;
    out.push(result, k)?;
    out.push(" { try collections.", k)?;
    out.push(helper, k)?;
    out.push("(item) }\n", k)?;
    marks.glue(node.origin, start, out, k)
}
fn project(
    model: &Model<'_>,
    node: &Node<'_>,
    name: &str,
    child: Reference<'_>,
    helper: &str,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = out.position();
    head(node.id, name, out, k)?;
    out.push("(_ item: ", k)?;
    item(node.id, out, k)?;
    let child_id = model.resolve(child, k)?;
    if matches!(model.get(child_id, k)?.shape, Shape::Callable(_)) {
        out.push(") throws -> ", k)?;
        item(child_id, out, k)?;
        out.push(" {\n        let child = try collections.", k)?;
        out.push(helper, k)?;
        out.push(
            "(item)\n        defer { try? child.release() }\n        return try ",
            k,
        )?;
        token("sourceBox", child_id, out, k)?;
        out.push("(child)\n    }\n", k)?;
    } else {
        out.push(") throws -> CoreItem<", k)?;
        ty(model, child, out, k)?;
        out.push("> { try collections.", k)?;
        out.push(helper, k)?;
        out.push("(item) }\n", k)?;
    }
    marks.glue(node.origin, start, out, k)
}
