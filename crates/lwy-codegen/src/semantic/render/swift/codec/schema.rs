//! Structured Swift literals for the exact shared schema and authored codec identity.
use super::*;
pub(super) fn source(
    recipe: &Recipe,
    marks: &mut Marks,
    request: &TypeEmissionRequest,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let origin = node(request, recipe.projection.root, k)?.origin;
    let start = out.position();
    out.push("private func ", k)?;
    token(
        "lwy_codec_schema",
        recipe.projection.request_index,
        None,
        out,
        k,
    )?;
    out.push("(_ maxNodes: UInt32, _ maxEdges: UInt64) throws -> CoreSchemaDescriptor {\n    try CoreSchemaDescriptor(root: ", k)?;
    out.unsigned(u64::from(recipe.projection.descriptor.root.0), k)?;
    out.push(", definitions: [\n", k)?;
    for (index, (id, n)) in recipe.projection.descriptor.definitions.iter().enumerate() {
        k.unit()?;
        if u32::try_from(index).map_err(|_| E::Limit)? != id.0 {
            return Err(E::ProjectionMismatch);
        }
        out.push("        ", k)?;
        shape(n, out, k)?;
        out.push(",\n", k)?;
    }
    out.push(
        "    ], maxNodes: maxNodes, maxEdges: maxEdges)\n}\nprivate func ",
        k,
    )?;
    token(
        "lwy_codec_identity",
        recipe.projection.request_index,
        None,
        out,
        k,
    )?;
    out.push(
        "() throws -> CoreCodecIdentity {\n    try CoreCodecIdentity(",
        k,
    )?;
    let identity = &recipe.projection.identity;
    for (index, (label, value)) in [
        ("edition", &identity.edition),
        ("package", &identity.package),
        ("module", &identity.module),
        ("rootType", &identity.root_type),
    ]
    .into_iter()
    .enumerate()
    {
        k.unit()?;
        if index != 0 {
            out.push(", ", k)?;
        }
        out.push(label, k)?;
        out.push(": ", k)?;
        out.literal(value, k)?;
    }
    out.push(", profile: ", k)?;
    out.push(profile(identity.profile).0, k)?;
    out.push(", schemaVersion: ", k)?;
    out.unsigned(u64::from(identity.schema_version), k)?;
    out.push(")\n}\n", k)?;
    marks.declaration(origin, start, out, k)
}
pub(super) fn profile(p: CodecProfile) -> (&'static str, &'static str, &'static str) {
    match p {
        CodecProfile::PortableJsonV1 => (".portableJsonV1", "CorePortableJsonV1", ".portable"),
        CodecProfile::LegacyDeclV1 => (".legacyDeclV1", "CoreLegacyDeclV1", ".legacy"),
        CodecProfile::CheckedLegacyV1 => {
            (".checkedLegacyV1", "CoreCheckedLegacyV1", ".checkedLegacy")
        }
    }
}
fn id(id: SchemaId, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.unsigned(u64::from(id.0), k)
}
fn ids(values: &[SchemaId], out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("[", k)?;
    for (i, value) in values.iter().enumerate() {
        k.unit()?;
        if i != 0 {
            out.push(", ", k)?;
        }
        id(*value, out, k)?;
    }
    out.push("]", k)
}
fn fields(values: &[SchemaField], out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("[", k)?;
    for (i, field) in values.iter().enumerate() {
        k.unit()?;
        if i != 0 {
            out.push(", ", k)?;
        }
        out.push("CoreSchemaField(wireName: ", k)?;
        out.literal(&field.wire_name, k)?;
        out.push(", child: ", k)?;
        id(field.child, out, k)?;
        out.push(
            if field.presence == FieldPresence::Optional {
                ", presence: .optional)"
            } else {
                ", presence: .required)"
            },
            k,
        )?;
    }
    out.push("]", k)
}
fn shape(n: &SchemaNode, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    match n {
        SchemaNode::Scalar(kind) => {
            out.push(".scalar(.", k)?;
            out.push(super::recipes::scalar(*kind)?, k)?;
            out.push(")", k)
        }
        SchemaNode::Never => out.push(".never", k),
        SchemaNode::Tuple(v) => {
            out.push(".tuple(", k)?;
            ids(v, out, k)?;
            out.push(")", k)
        }
        SchemaNode::Array { element, length } => {
            out.push(".array(element: ", k)?;
            id(*element, out, k)?;
            out.push(", length: ", k)?;
            match length {
                Some(n) => out.unsigned(*n, k)?,
                None => out.push("nil", k)?,
            }
            out.push(")", k)
        }
        SchemaNode::Map {
            key,
            value,
            representation,
        } => {
            out.push(".map(key: ", k)?;
            id(*key, out, k)?;
            out.push(", value: ", k)?;
            id(*value, out, k)?;
            out.push(
                if *representation == MapRepresentation::StringObject {
                    ", representation: .stringObject)"
                } else {
                    ", representation: .entryArray)"
                },
                k,
            )
        }
        SchemaNode::Set(v)
        | SchemaNode::Option(v)
        | SchemaNode::Nullable(v)
        | SchemaNode::Presence(v) => {
            out.push(
                match n {
                    SchemaNode::Set(_) => ".set(",
                    SchemaNode::Option(_) => ".option(",
                    SchemaNode::Nullable(_) => ".nullable(",
                    _ => ".presence(",
                },
                k,
            )?;
            id(*v, out, k)?;
            out.push(")", k)
        }
        SchemaNode::Result { ok: a, error: b }
        | SchemaNode::Outcome {
            success: a,
            error: b,
        } => {
            out.push(
                if matches!(n, SchemaNode::Result { .. }) {
                    ".result(ok: "
                } else {
                    ".outcome(success: "
                },
                k,
            )?;
            id(*a, out, k)?;
            out.push(", error: ", k)?;
            id(*b, out, k)?;
            out.push(")", k)
        }
        SchemaNode::Record { name, fields: f } => {
            out.push(".record(name: ", k)?;
            out.literal(name, k)?;
            out.push(", fields: ", k)?;
            fields(f, out, k)?;
            out.push(")", k)
        }
        SchemaNode::Enum { name, wire_values } => {
            out.push(".enumeration(name: ", k)?;
            out.literal(name, k)?;
            out.push(", wireValues: [", k)?;
            for (i, value) in wire_values.iter().enumerate() {
                k.unit()?;
                if i != 0 {
                    out.push(", ", k)?;
                }
                out.literal(value, k)?;
            }
            out.push("])", k)
        }
        SchemaNode::Union { name, tag, cases } => {
            out.push(".union(name: ", k)?;
            out.literal(name, k)?;
            out.push(", tag: ", k)?;
            out.literal(tag, k)?;
            out.push(", cases: [", k)?;
            for (i, case) in cases.iter().enumerate() {
                k.unit()?;
                if i != 0 {
                    out.push(", ", k)?;
                }
                out.push("CoreSchemaCase(tag: ", k)?;
                out.literal(&case.tag, k)?;
                out.push(", payload: ", k)?;
                fields(&case.payload, out, k)?;
                out.push(")", k)?;
            }
            out.push("])", k)
        }
        SchemaNode::Newtype { name, underlying } => {
            out.push(".newtype(name: ", k)?;
            out.literal(name, k)?;
            out.push(", underlying: ", k)?;
            id(*underlying, out, k)?;
            out.push(")", k)
        }
    }
}
