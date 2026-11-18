//! Receiver-owned named child projection for a required public nominal list field.
use super::*;

pub(super) fn element(
    model: &Model<'_>,
    field: &Field<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<Id>, E> {
    if field.optional || field.visibility != Visibility::Public {
        return Ok(None);
    }
    let Shape::List(child) = model.get(model.resolve(field.ty, k)?, k)?.shape else {
        return Ok(None);
    };
    let id = model.resolve(child, k)?;
    Ok(model.get(id, k)?.shape.identity().map(|_| id))
}

pub(super) fn source(
    model: &Model<'_>,
    n: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    members::fields(n, |case, index, field| {
        let Some(child) = element(model, field, k)? else {
            return Ok(());
        };
        let start = out.position();
        out.push("public extension ", k)?;
        value::name(n.id, out, k)?;
        out.push(" {\n    func ", k)?;
        members::name("element", n.id, case, index, out, k)?;
        out.push("(_ index: LUInt64) throws -> ", k)?;
        value::name(child, out, k)?;
        out.push("? {\n        let list = try owner.", k)?;
        members::name("project", n.id, case, index, out, k)?;
        out.push("(self)\n        defer { try? list.release() }\n        guard let item = try list.get(index.hostValue) else { return nil }\n        defer { try? item.release() }\n        return try owner.", k)?;
        token("adopt", child, out, k)?;
        out.push("(item)\n    }\n}\n", k)?;
        marks.glue(field.origin, start, out, k)
    })
}
