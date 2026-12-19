//! Finite public nominal registration and typed original-store operations.
use super::{representation, source_marks::Marks, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
mod identity;
mod list_members;
mod registration;
pub(in crate::semantic::render::swift) mod members;
mod value;
mod naming;
mod body;
mod shape;
use body::{body_callable, body_decision, body_staging, body_storage};
use shape::{conversion, operations, product, sequence};
pub(in crate::semantic::render::swift) use value::name as value_name;

use super::value::{Field, Fields, Id, Model, Node, Reference, Shape};
pub(in crate::semantic::render::swift) fn marker(
    id: Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    super::value::token("LwyNominal", id, out, k)
}
pub(in crate::semantic::render::swift) fn token(
    prefix: &str,
    id: Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    super::value::token(prefix, id, out, k)
}
fn ty(
    model: &Model<'_>,
    reference: Reference<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    representation::value(
        model,
        model.resolve(reference, k)?,
        representation::Position::Item,
        out,
        k,
    )
}

pub(in crate::semantic::render::swift) fn source(
    model: &Model<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut any = false;
    let mut json = false;
    for id in model.ids() {
        if model.canonical(id) != id {
            k.unit()?;
            continue;
        }
        let n = model.get(id, k)?;
        k.unit()?;
        json |= matches!(n.shape, Shape::Scalar(ScalarKind::Json));
        any |= sequence::supported(n.shape) || body_storage::supported(n.shape);
        if matches!(n.shape, Shape::Callable(_)) {
            let start = out.position();
            out.push("public enum ", k)?;
            token("LwySourceCallableKey", n.id, out, k)?;
            out.push(" {}\n", k)?;
            marks.declaration(n.origin, start, out, k)?;
        }
        if product::fields(n.shape).is_some() {
            any = true;
            let start = out.position();
            out.push("public enum ", k)?;
            token("LwyProduct", n.id, out, k)?;
            out.push(" {}\n", k)?;
            product::wrapper(n.id, out, k)?;
            marks.declaration(n.origin, start, out, k)?;
        }
        if n.shape.identity().is_some() {
            any = true;
            let start = out.position();
            out.push("public enum ", k)?;
            marker(n.id, out, k)?;
            out.push(" {}\n", k)?;
            value::source(&n, out, k)?;
            marks.declaration(n.origin, start, out, k)?;
            list_members::source(model, &n, marks, out, k)?;
        }
    }
    if !any {
        return Ok(());
    }
    out.push("\npublic final class LwyNominalBindings {\n    private let registry: CoreNominals\n    private let ownsRegistry: Bool\n    private let collections: CoreCollections\n", k)?;
    if json {
        out.push("    private let json: CoreJson\n", k)?;
    }
    for id in model.ids() {
        if model.canonical(id) != id {
            k.unit()?;
            continue;
        }
        let n = model.get(id, k)?;
        k.unit()?;
        if let Some(fields) = product::fields(n.shape) {
            product::declaration(model, n.id, fields, out, k)?;
        } else if sequence::supported(n.shape) || matches!(n.shape, Shape::Callable(_)) {
            sequence::declaration(model, n.id, out, k)?;
        }
        if n.shape.identity().is_none() {
            continue;
        }
        out.push("    private let ", k)?;
        token("d", n.id, out, k)?;
        out.push(": CoreNominalDefinition<", k)?;
        marker(n.id, out, k)?;
        out.push(">\n", k)?;
        members::declarations(model, &n, marks, out, k)?;
    }
    out.push(
        "    public convenience init(collections: CoreCollections, costs: CoreNominalProfileCosts",
        k,
    )?;
    if json {
        out.push(", json: CoreJson", k)?;
    }
    out.push(") throws {\n        let r = try CoreNominals(collections: collections, costs: costs)\n        try self.init(registry: r, collections: collections", k)?;
    if json {
        out.push(", json: json", k)?;
    }
    out.push(", ownsRegistry: true)\n    }\n    fileprivate init(registry r: CoreNominals, collections: CoreCollections", k)?;
    if json {
        out.push(", json: CoreJson", k)?;
    }
    out.push(
        ", ownsRegistry: Bool) throws {\n        self.ownsRegistry = ownsRegistry\n",
        k,
    )?;
    if json {
        out.push("        self.json = json\n", k)?;
    }
    out.push(
        "        self.collections = collections\n        self.registry = r\n        do {\n",
        k,
    )?;
    registration::source(model, marks, out, k)?;
    for id in model.ids() {
        if model.canonical(id) != id {
            k.unit()?;
            continue;
        }
        let n = model.get(id, k)?;
        k.unit()?;
        if let Some(fields) = product::fields(n.shape) {
            product::retain(model, n.id, fields, out, k)?;
        } else if sequence::supported(n.shape) || matches!(n.shape, Shape::Callable(_)) {
            sequence::retain(n.id, out, k)?;
        }
        if n.shape.identity().is_none() {
            continue;
        }
        members::registration(model, &n, marks, out, k)?;
        out.push("            try ", k)?;
        token("d", n.id, out, k)?;
        out.push(".finish()\n", k)?;
        out.push("            self.", k)?;
        token("d", n.id, out, k)?;
        out.push(" = ", k)?;
        token("d", n.id, out, k)?;
        out.push("\n", k)?;
    }
    out.push("            if ownsRegistry { try r.seal() }\n        } catch { if ownsRegistry { r.close() }; throw error }\n    }\n    public func close() { if ownsRegistry { registry.close() } }\n    deinit { if ownsRegistry { registry.close() } }\n", k)?;
    for id in model.ids() {
        if model.canonical(id) != id {
            k.unit()?;
            continue;
        }
        let n = model.get(id, k)?;
        k.unit()?;
        body_storage::emit(model, &n, marks, out, k)?;
        body_decision::emit(model, &n, marks, out, k)?;
        body_staging::emit(model, &n, marks, out, k)?;
        if let Some(fields) = product::fields(n.shape) {
            product::methods(model, n.id, fields, n.origin, marks, out, k)?;
        } else if sequence::supported(n.shape) {
            sequence::methods(model, &n, marks, out, k)?;
        }
        if n.shape.identity().is_some() {
            let start = out.position();
            value::owner_methods(&n, out, k)?;
            marks.glue(n.origin, start, out, k)?;
            operations::source(model, &n, marks, out, k)?;
        }
    }
    out.push("    internal func sourceCheck(_ context: borrowing CallContextV1) throws { try context.sourceCheckRegistry(registry) }\n", k)?;
    super::registered_factory::source(model, json, marks, out, k)?;
    out.push("}\n\n", k)
}

pub(in crate::semantic::render::swift) fn validate(
    request: &TypeEmissionRequest,
    support: &[crate::semantic::target_resource::SupportTypeDefinitionV1],
    symbol_limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<(), crate::semantic::validate::RenderRejected> {
    use super::rejection;
    let model = Model::new(request, support, k).map_err(rejection::resource)?;
    naming::validate(&model, symbol_limit, k).map_err(rejection::resource)?;
    if !super::value::acyclic(&model, k).map_err(rejection::resource)? {
        return Err(rejection::incomplete(
            "Swift structural-only recursive aliases require a concrete finite representation; nominal recursion already uses public witnesses",
            None,
        ));
    }
    for id in model.ids() {
        k.unit().map_err(rejection::resource)?;
        let n = model.get(id, k).map_err(rejection::resource)?;
        match n.shape {
            Shape::Unavailable(message) => return Err(rejection::missing(message, Some(n.origin))),
            Shape::Map { .. } | Shape::Set(_) => {
                return Err(rejection::missing(
                    "Swift keyed aggregate emission requires the actual approved private Hash callable and engine loan adapter",
                    Some(n.origin),
                ));
            }
            _ => {}
        }
        if matches!(id, Id::Library(i) if model.canonical(id) == id && !model.support[i].derives.is_empty())
        {
            return Err(rejection::incomplete(
                "Swift selected Library derive operation emission is not implemented",
                Some(n.origin),
            ));
        }
        if matches!(id, Id::Graph(_))
            && n.shape.identity().is_some()
            && super::member_api::scalar_reference(&model, ScalarKind::Bool, k)
                .map_err(rejection::resource)?
                .is_none()
        {
            return Err(rejection::incomplete(
                "Swift indexed nominal validation/matching requires the actual Graph or Library Bool support reference",
                Some(n.origin),
            ));
        }
        for reference in n.shape.children().into_iter().flatten() {
            let child = model
                .get(model.resolve(reference, k).map_err(rejection::resource)?, k)
                .map_err(rejection::resource)?;
            if matches!(child.shape, Shape::Scalar(ScalarKind::Regex)) {
                return Err(rejection::missing(
                    "APP public typed CoreItem<CoreRegex> boxing/projection is required",
                    Some(child.origin),
                ));
            }
        }
        let mut missing = None;
        let mut missing_presence = None;
        if let Shape::Tuple(fields) = n.shape {
            for field in fields.iter() {
                let child = model
                    .get(model.resolve(field, k).map_err(rejection::resource)?, k)
                    .map_err(rejection::resource)?;
                if matches!(child.shape, Shape::Scalar(ScalarKind::Regex)) {
                    missing =
                        Some("APP public typed CoreItem<CoreRegex> boxing/projection is required");
                }
            }
        }
        members::fields(&n, |_, _, f| {
            if matches!(id, Id::Graph(_))
                && f.optional
                && match super::member_api::field_reference(&model, *f, k) {
                    Ok(_) => false,
                    Err(E::MissingReference) => true,
                    Err(error) => return Err(error),
                }
            {
                missing_presence = Some(f.origin);
            }
            let child = model.get(model.resolve(f.ty, k)?, k)?;
            if matches!(child.shape, Shape::Scalar(ScalarKind::Regex)) {
                missing =
                    Some("APP public typed CoreItem<CoreRegex> boxing/projection is required");
            }
            Ok(())
        })
        .map_err(rejection::resource)?;
        if let Some(origin) = missing_presence {
            return Err(rejection::incomplete(
                "Swift indexed optional member result requires its actual admitted Graph Presence or full Library Presence support body; no synthetic Graph ID is allocated",
                Some(origin),
            ));
        }
        if let Some(message) = missing {
            return Err(rejection::missing(message, Some(n.origin)));
        }
    }
    Ok(())
}
