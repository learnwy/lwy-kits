//! Typed storage and construction ports for ordinary Source callables.
use super::*;

pub(in crate::semantic::render::swift::model::nominal) fn emit(
    model: &Model<'_>,
    node: &Node<'_>,
    signature: &Callable,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !supported(model, node.id, k)? {
        return Ok(());
    }
    out.push("    internal typealias ", k)?;
    token("LwySourceEntry", node.id, out, k)?;
    out.push(" = (borrowing CallContextV1", k)?;
    for parameter in &signature.parameters {
        out.push(", ", k)?;
        token("LwySourceItem", Id::Graph(parameter.ty), out, k)?;
    }
    out.push(") throws -> ", k)?;
    token("LwySourceItem", Id::Graph(signature.returns), out, k)?;
    out.push("\n", k)?;
    let start = out.position();
    out.push("    internal typealias ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(" = CoreSourceCallable<", k)?;
    token("LwySourceCallableKey", node.id, out, k)?;
    out.push(", ", k)?;
    token("LwySourceEntry", node.id, out, k)?;
    out.push(">\n", k)?;
    marks.glue(node.origin, start, out, k)?;

    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceMakeCallable", node.id, out, k)?;
    out.push(
        "(_ context: borrowing CallContextV1, _ entry: @escaping ",
        k,
    )?;
    token("LwySourceEntry", node.id, out, k)?;
    out.push(", _ retire: @escaping () -> Void) throws -> ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(" {\n        try context.sourceCallable(of: ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(".self, type: ", k)?;
    token("t", node.id, out, k)?;
    out.push(", entry: entry, retireCaptures: retire)\n    }\n", k)?;
    marks.glue(node.origin, start, out, k)?;

    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceBox", node.id, out, k)?;
    out.push("(_ item: ", k)?;
    stored(model, node.id, out, k)?;
    out.push(") throws -> ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(" { try ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(".fromStored(item, using: ", k)?;
    token("t", node.id, out, k)?;
    out.push(") }\n", k)?;
    marks.glue(node.origin, start, out, k)?;

    let start = out.position();
    out.push("    internal func ", k)?;
    token("sourceUnbox", node.id, out, k)?;
    out.push("(_ value: ", k)?;
    token("LwySourceItem", node.id, out, k)?;
    out.push(") throws -> ", k)?;
    stored(model, node.id, out, k)?;
    out.push(" { try value.boxed(using: ", k)?;
    token("t", node.id, out, k)?;
    out.push(") }\n", k)?;
    marks.glue(node.origin, start, out, k)
}

fn stored(model: &Model<'_>, id: Id, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    representation::value(model, id, representation::Position::StoredMember, out, k)
}

pub(in crate::semantic::render::swift::model::nominal) fn supported(
    model: &Model<'_>,
    entry: Id,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let mut pending = Vec::new();
    let mut active = Vec::new();
    let mut complete = Vec::new();
    push(&mut pending, (entry, false), k)?;
    while let Some((id, exit)) = pending.pop() {
        k.unit()?;
        if exit {
            active.pop();
            push(&mut complete, id, k)?;
            continue;
        }
        if contains(&complete, id, k)? {
            continue;
        }
        if contains(&active, id, k)? {
            return Ok(false);
        }
        let shape = model.get(id, k)?.shape;
        let Shape::Callable(signature) = shape else {
            if !body_storage::supported(shape) {
                return Ok(false);
            }
            continue;
        };
        if signature.mode != CallMode::Sync
            || signature.return_ownership != ReturnOwnership::Value
            || !signature.effects.is_empty()
        {
            return Ok(false);
        }
        push(&mut active, id, k)?;
        push(&mut pending, (id, true), k)?;
        for parameter in &signature.parameters {
            if parameter.ownership == Ownership::Own {
                return Ok(false);
            }
            push(&mut pending, (Id::Graph(parameter.ty), false), k)?;
        }
        push(&mut pending, (Id::Graph(signature.returns), false), k)?;
    }
    Ok(true)
}

fn contains(ids: &[Id], id: Id, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    for prior in ids {
        k.unit()?;
        if *prior == id {
            return Ok(true);
        }
    }
    Ok(false)
}

fn push<T>(items: &mut Vec<T>, item: T, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    k.admit_items(1)?;
    items.try_reserve(1).map_err(|_| E::Limit)?;
    items.push(item);
    Ok(())
}
