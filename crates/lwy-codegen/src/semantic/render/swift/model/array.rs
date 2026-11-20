//! Graph-specific fixed-length values validate the const before acquiring a lease.
use super::{representation, text::Text};
use crate::semantic::target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel};

pub(in crate::semantic::render::swift) fn value_name(
    id: super::value::Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    super::value::token("LwyArray", id, out, k)
}
pub(in crate::semantic::render::swift) fn source(
    model: &super::value::Model<'_>,
    marks: &mut super::source_marks::Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for id in model.ids() {
        k.unit()?;
        if model.canonical(id) != id {
            continue;
        }
        let n = model.get(id, k)?;
        let super::value::Shape::Array { element, length } = n.shape else {
            continue;
        };
        let start = out.position();
        out.push("public struct ", k)?;
        value_name(n.id, out, k)?;
        out.push(" {\n    private let storage: CoreFixedArray<", k)?;
        representation::value(
            model,
            model.resolve(element, k)?,
            representation::Position::Item,
            out,
            k,
        )?;
        out.push(">\n    public init(_ value: CoreFixedArray<", k)?;
        representation::value(
            model,
            model.resolve(element, k)?,
            representation::Position::Item,
            out,
            k,
        )?;
        out.push(">) throws {\n        guard value.length == ", k)?;
        out.unsigned(length, k)?;
        out.push(" else { throw CoreCollectionError.range }\n        storage = try value.clone()\n    }\n    public var length: UInt64 { ", k)?;
        out.unsigned(length, k)?;
        out.push(" }\n    public func count() throws -> UInt64 { try storage.count() }\n    public func get(_ index: UInt64) throws -> CoreItem<", k)?;
        representation::value(
            model,
            model.resolve(element, k)?,
            representation::Position::Item,
            out,
            k,
        )?;
        out.push(">? { try storage.get(index) }\n    public func clone() throws -> Self { try Self(storage) }\n    public func release() throws { try storage.release() }\n    public func boxed(using collections: CoreCollections) throws -> CoreItem<CoreArrayShape<", k)?;
        representation::value(
            model,
            model.resolve(element, k)?,
            representation::Position::Item,
            out,
            k,
        )?;
        out.push(">> { try collections.arrayValue(storage) }\n    public static func adopt(_ item: CoreItem<CoreArrayShape<", k)?;
        representation::value(
            model,
            model.resolve(element, k)?,
            representation::Position::Item,
            out,
            k,
        )?;
        out.push(">>, using collections: CoreCollections) throws -> Self {\n        let value = try collections.arrayProjection(item)\n        defer { try? value.release() }\n        return try Self(value)\n    }\n}\n", k)?;
        marks.declaration(n.origin, start, out, k)?;
    }
    Ok(())
}
