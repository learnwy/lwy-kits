//! Private CoreItem representations used by the generated Swift activation.
use super::*;

pub(in crate::semantic::render::swift::model::nominal) fn supported(shape: Shape<'_>) -> bool {
    !matches!(
        shape,
        Shape::Unavailable(_)
            | Shape::Scalar(ScalarKind::Never | ScalarKind::Regex)
            | Shape::Map { .. }
            | Shape::Set(_)
    )
}

pub(in crate::semantic::render::swift::model::nominal) fn emit(
    model: &Model<'_>,
    node: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if let Shape::Callable(signature) = node.shape {
        return super::body_callable::emit(model, node, signature, marks, out, k);
    }
    if !supported(node.shape) {
        return Ok(());
    }
    let start = out.position();
    out.push("    internal typealias ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(" = CoreItem<", k)?;
    representation::value(model, node.id, representation::Position::Item, out, k)?;
    out.push(">\n", k)?;
    marks.glue(node.origin, start, out, k)?;
    let reference = match node.id {
        Id::Graph(id) => Reference::Graph(id),
        Id::Library(i) => Reference::Supplied(&model.support[i].reference),
    };
    let field = Field {
        name: "",
        wire_name: "",
        ty: reference,
        optional: false,
        visibility: Visibility::Private,
        origin: node.origin,
    };
    if let Shape::Nullable(inner) = node.shape {
        let start = out.position();
        out.push("    internal func ", k)?;
        token("sourceNull", node.id, out, k)?;
        out.push("() throws -> ", k)?;
        token("LwySourceItem", node.id, out, k)?;
        out.push(" { try collections.null(of: ", k)?;
        ty(model, inner, out, k)?;
        out.push(".self) }\n", k)?;
        marks.glue(node.origin, start, out, k)?;
    }
    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceBox", node.id, out, k)?;
    out.push("(_ value: ", k)?;
    conversion::value_type(model, &field, out, k)?;
    out.push(") throws -> ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(" {\n", k)?;
    conversion::validate_pack(model, &field, "value", out, k)?;
    out.push("        return try ", k)?;
    conversion::expression(model, &field, "value", true, out, k)?;
    if conversion::borrowed(model, &field, k)? {
        out.push(".clone()", k)?;
    }
    out.push("\n    }\n", k)?;
    marks.glue(node.origin, start, out, k)?;
    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceUnbox", node.id, out, k)?;
    out.push("(_ item: ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(") throws -> ", k)?;
    conversion::value_type(model, &field, out, k)?;
    out.push(
        if matches!(node.shape, Shape::Scalar(ScalarKind::Unit))
            || matches!(node.shape, Shape::Tuple(fields) if fields.is_empty())
        {
            " {\n        return "
        } else {
            " {\n        return try "
        },
        k,
    )?;
    conversion::expression(model, &field, "item", false, out, k)?;
    out.push("\n    }\n", k)?;
    marks.glue(node.origin, start, out, k)
}
