//! Typed caches for the admitted finite non-nominal shape closure.
use super::*;
pub(super) fn scalar(kind: ScalarKind) -> Result<&'static str, E> {
    Ok(match kind {
        ScalarKind::Bool => "bool",
        ScalarKind::Unit => "unit",
        ScalarKind::Never => "never",
        ScalarKind::Int8 => "int8",
        ScalarKind::Int16 => "int16",
        ScalarKind::Int32 => "int32",
        ScalarKind::Int64 => "int64",
        ScalarKind::UInt8 => "uint8",
        ScalarKind::UInt16 => "uint16",
        ScalarKind::UInt32 => "uint32",
        ScalarKind::UInt64 => "uint64",
        ScalarKind::Float32 => "float32",
        ScalarKind::Float64 => "float64",
        ScalarKind::BigInt => "bigInt",
        ScalarKind::Decimal => "decimal",
        ScalarKind::Scalar => "scalar",
        ScalarKind::String => "string",
        ScalarKind::Bytes => "bytes",
        ScalarKind::Duration => "duration",
        ScalarKind::Json => "json",
        ScalarKind::Regex => return Err(E::ProjectionMismatch),
    })
}
pub(super) fn source(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let index = recipe.projection.request_index;
    let start = out.position();
    out.push("fileprivate final class ", k)?;
    token("LwyCodecRecipe", index, None, out, k)?;
    out.push(" {\n", k)?;
    for id in &recipe.nodes {
        k.unit()?;
        out.push("    private var ", k)?;
        token("cache", index, Some(*id), out, k)?;
        out.push(": CoreCodecShape<", k)?;
        item_type(request, *id, out, k)?;
        out.push(">?\n", k)?;
    }
    out.push("    init() {}\n", k)?;
    for id in &recipe.nodes {
        k.unit()?;
        method(recipe, request, *id, out, k)?;
    }
    out.push("}\n", k)?;
    marks.glue(
        node(request, recipe.projection.root, k)?.origin,
        start,
        out,
        k,
    )
}
fn method(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let index = recipe.projection.request_index;
    out.push("    func ", k)?;
    token("lwy_codec_item", index, Some(id), out, k)?;
    out.push("() throws -> CoreCodecShape<", k)?;
    item_type(request, id, out, k)?;
    out.push("> {\n        if let value = ", k)?;
    token("cache", index, Some(id), out, k)?;
    out.push(" { return value }\n", k)?;
    out.push("        let value = try ", k)?;
    token("lwy_codec_body", index, Some(id), out, k)?;
    out.push("()\n        ", k)?;
    token("cache", index, Some(id), out, k)?;
    out.push(" = value\n        return value\n", k)?;
    out.push("    }\n    private func ", k)?;
    token("lwy_codec_body", index, Some(id), out, k)?;
    out.push("() throws -> CoreCodecShape<", k)?;
    item_type(request, id, out, k)?;
    out.push("> {\n        return ", k)?;
    expression(recipe, request, node(request, id, k)?, out, k)?;
    out.push("\n    }\n", k)
}
pub(super) fn child(
    codec: u32,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("try ", k)?;
    token("lwy_codec_item", codec, Some(id), out, k)?;
    out.push("()", k)
}
fn expression(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    n: &TypeNode,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let index = recipe.projection.request_index;
    match &n.shape {
        TypeShape::Scalar(kind) => {
            out.push("CoreCodecs.", k)?;
            out.push(scalar(*kind)?, k)?;
            out.push("Item", k)
        }
        TypeShape::Tuple(ids) if ids.len() == 2 => binary(index, "pair", ids[0], ids[1], out, k),
        TypeShape::List(id)
        | TypeShape::Option(id)
        | TypeShape::Nullable(id)
        | TypeShape::Presence(id) => {
            out.push("try CoreCodecs.", k)?;
            out.push(
                match n.shape {
                    TypeShape::List(_) => "list",
                    TypeShape::Option(_) => "option",
                    TypeShape::Nullable(_) => "nullable",
                    _ => "presence",
                },
                k,
            )?;
            out.push("(", k)?;
            child(index, *id, out, k)?;
            out.push(")", k)
        }
        TypeShape::Array { element, length } => {
            out.push("try CoreCodecs.array(", k)?;
            child(index, *element, out, k)?;
            out.push(", length: ", k)?;
            out.unsigned(*length, k)?;
            out.push(")", k)
        }
        TypeShape::Result { ok, error } => binary(index, "result", *ok, *error, out, k),
        TypeShape::Outcome { success, error } => binary(index, "outcome", *success, *error, out, k),
        TypeShape::Range(integer) => {
            out.push("try CoreCodecs.range", k)?;
            range_name(&node(request, *integer, k)?.shape, out, k)?;
            out.push("Item()", k)
        }
        _ => Err(E::ProjectionMismatch),
    }
}
fn binary(
    index: u32,
    name: &str,
    a: TypeId,
    b: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("try CoreCodecs.", k)?;
    out.push(name, k)?;
    out.push("(", k)?;
    child(index, a, out, k)?;
    out.push(", ", k)?;
    child(index, b, out, k)?;
    out.push(")", k)
}
pub(super) fn range_name(
    shape: &TypeShape,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(
        match shape {
            TypeShape::Scalar(ScalarKind::Int8) => "Int8",
            TypeShape::Scalar(ScalarKind::Int16) => "Int16",
            TypeShape::Scalar(ScalarKind::Int32) => "Int32",
            TypeShape::Scalar(ScalarKind::Int64) => "Int64",
            TypeShape::Scalar(ScalarKind::UInt8) => "UInt8",
            TypeShape::Scalar(ScalarKind::UInt16) => "UInt16",
            TypeShape::Scalar(ScalarKind::UInt32) => "UInt32",
            TypeShape::Scalar(ScalarKind::UInt64) => "UInt64",
            _ => return Err(E::RangeMismatch),
        },
        k,
    )
}
