//! Heterogeneous products use sealed typed Store rows, not host tuples.
use super::*;
use crate::semantic::render::swift::model::value::References;

pub(in crate::semantic::render::swift::model::nominal) fn fields(
    shape: Shape<'_>,
) -> Option<References<'_>> {
    match shape {
        Shape::Tuple(fields) if !fields.is_empty() && fields.len() != 2 => Some(fields),
        _ => None,
    }
}

fn marker_type(id: Id, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("CoreProductShape<", k)?;
    token("LwyProduct", id, out, k)?;
    out.push(">", k)
}

pub(in crate::semantic::render::swift::model::nominal) fn wrapper(
    id: Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("public final class ", k)?;
    token("LwyProductValue", id, out, k)?;
    out.push(
        " {\n    fileprivate let owner: LwyNominalBindings\n    fileprivate let item: CoreItem<",
        k,
    )?;
    marker_type(id, out, k)?;
    out.push(
        ">\n    fileprivate init(_ owner: LwyNominalBindings, _ item: CoreItem<",
        k,
    )?;
    marker_type(id, out, k)?;
    out.push(
        ">) { self.owner = owner; self.item = item }\n    public func clone() throws -> ",
        k,
    )?;
    token("LwyProductValue", id, out, k)?;
    out.push(" { try ", k)?;
    token("LwyProductValue", id, out, k)?;
    out.push("(owner, item.clone()) }\n    public func release() throws { try item.release() }\n    public func value() throws -> CoreItem<", k)?;
    marker_type(id, out, k)?;
    out.push("> { try item.clone() }\n}\n", k)
}

pub(in crate::semantic::render::swift::model::nominal) fn declaration(
    model: &Model<'_>,
    id: Id,
    fields: References<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("    private let ", k)?;
    token("t", id, out, k)?;
    out.push(": CoreNominalType<", k)?;
    marker_type(id, out, k)?;
    out.push(">\n", k)?;
    for (index, field) in fields.iter().enumerate() {
        k.unit()?;
        out.push("    private let ", k)?;
        members::name("pField", id, None, index, out, k)?;
        out.push(": CoreNominalType<", k)?;
        ty(model, field, out, k)?;
        out.push(">\n", k)?;
    }
    Ok(())
}

pub(in crate::semantic::render::swift::model::nominal) fn retain(
    model: &Model<'_>,
    id: Id,
    fields: References<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("            self.", k)?;
    token("t", id, out, k)?;
    out.push(" = ", k)?;
    token("t", id, out, k)?;
    out.push("\n", k)?;
    for (index, field) in fields.iter().enumerate() {
        k.unit()?;
        out.push("            self.", k)?;
        members::name("pField", id, None, index, out, k)?;
        out.push(" = ", k)?;
        token("t", model.resolve(field, k)?, out, k)?;
        out.push("\n", k)?;
    }
    Ok(())
}

pub(in crate::semantic::render::swift::model::nominal) fn registration(
    model: &Model<'_>,
    id: Id,
    fields: References<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("product(", k)?;
    token("LwyProduct", id, out, k)?;
    out.push(".self, fields: [", k)?;
    for (index, field) in fields.iter().enumerate() {
        k.unit()?;
        if index != 0 {
            out.push(", ", k)?;
        }
        token("t", model.resolve(field, k)?, out, k)?;
        out.push(".reference", k)?;
    }
    out.push("])", k)
}

pub(in crate::semantic::render::swift::model::nominal) fn methods(
    model: &Model<'_>,
    id: Id,
    fields: References<'_>,
    origin: OriginId,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = out.position();
    out.push("    internal func ", k)?;
    token("openProduct", id, out, k)?;
    out.push("() throws -> CoreSourceConstruction<CoreItem<", k)?;
    marker_type(id, out, k)?;
    out.push(">> { try registry.openProduct(", k)?;
    token("t", id, out, k)?;
    out.push(") }\n", k)?;
    marks.glue(origin, start, out, k)?;
    let start = out.position();
    out.push("    internal func ", k)?;
    token("adoptProduct", id, out, k)?;
    out.push("(_ value: CoreItem<", k)?;
    marker_type(id, out, k)?;
    out.push(">) throws -> ", k)?;
    token("LwyProductValue", id, out, k)?;
    out.push(" { try ", k)?;
    token("LwyProductValue", id, out, k)?;
    out.push("(self, registry.cloneProduct(value, type: ", k)?;
    token("t", id, out, k)?;
    out.push(")) }\n    internal func ", k)?;
    token("finishProduct", id, out, k)?;
    out.push("(_ construction: CoreSourceConstruction<CoreItem<", k)?;
    marker_type(id, out, k)?;
    out.push(">>) throws -> ", k)?;
    token("LwyProductValue", id, out, k)?;
    out.push(" {\n        let item = try construction.finish()\n        defer { try? item.release() }\n        return try ", k)?;
    token("adoptProduct", id, out, k)?;
    out.push("(item)\n    }\n", k)?;
    marks.glue(origin, start, out, k)?;
    for (index, field) in fields.iter().enumerate() {
        k.unit()?;
        if matches!(
            model.get(model.resolve(field, k)?, k)?.shape,
            Shape::Scalar(ScalarKind::Never)
        ) {
            continue;
        }
        let start = out.position();
        out.push("    internal func ", k)?;
        members::name("productField", id, None, index, out, k)?;
        out.push("(_ value: ", k)?;
        token("LwyProductValue", id, out, k)?;
        out.push(") throws -> ", k)?;
        let field = Field {
            name: "",
            wire_name: "",
            ty: field,
            optional: false,
            visibility: Visibility::Public,
            origin,
        };
        conversion::value_type(model, &field, out, k)?;
        out.push(
            " {\n        let item = try registry.productField(value.item, type: ",
            k,
        )?;
        token("t", id, out, k)?;
        out.push(", at: ", k)?;
        out.unsigned(index as u64, k)?;
        out.push(", as: ", k)?;
        members::name("pField", id, None, index, out, k)?;
        out.push(
            ")\n        defer { try? item.release() }\n        return try ",
            k,
        )?;
        conversion::expression(model, &field, "item", false, out, k)?;
        out.push("\n    }\n", k)?;
        marks.glue(origin, start, out, k)?;
    }
    Ok(())
}
