//! Root translations happen on each call, never inside a captured execution owner.
use super::*;

pub(super) fn native(shape: &TypeShape) -> bool {
    matches!(shape, TypeShape::Scalar(_) | TypeShape::Range(_))
}
pub(super) fn bridge(shape: &TypeShape) -> bool {
    matches!(
        shape,
        TypeShape::Tuple(_) | TypeShape::List(_) | TypeShape::Array { .. }
    )
}
pub(super) fn worker_type(
    request: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if native(&node(request, id, k)?.shape) {
        representation::image(request, id, out, k)
    } else {
        item_type(request, id, out, k)
    }
}
pub(super) fn shape(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let n = node(request, recipe.projection.root, k)?;
    if native(&n.shape) {
        match &n.shape {
            TypeShape::Scalar(kind) => {
                out.push("CoreCodecs.", k)?;
                out.push(recipes::scalar(*kind)?, k)?;
            }
            TypeShape::Range(integer) => {
                out.push("try CoreCodecs.range", k)?;
                recipes::range_name(&node(request, *integer, k)?.shape, out, k)?;
                out.push("()", k)?;
            }
            _ => return Err(E::ProjectionMismatch),
        }
    } else {
        out.push("try recipe.", k)?;
        token(
            "lwy_codec_item",
            recipe.projection.request_index,
            Some(n.id),
            out,
            k,
        )?;
        out.push("()", k)?;
    }
    Ok(())
}
pub(super) fn pack(shape: &TypeShape, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("        let item = try ", k)?;
    match shape {
        TypeShape::Tuple(_) => out.push("collections.pairValue(value)", k)?,
        TypeShape::List(_) => out.push("collections.listValue(value)", k)?,
        TypeShape::Array { .. } => out.push("value.boxed(using: collections)", k)?,
        _ => return Err(E::ProjectionMismatch),
    }
    out.push("\n        defer { try? item.release() }\n", k)
}
pub(super) fn unpack(
    request: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(
        "        defer { try? item.release() }\n        return try ",
        k,
    )?;
    match &node(request, id, k)?.shape {
        TypeShape::Tuple(_) => out.push("collections.pairProjection(item)", k)?,
        TypeShape::List(_) => out.push("collections.listProjection(item)", k)?,
        TypeShape::Array { .. } => {
            super::super::array::value_name(super::super::value::Id::Graph(id), out, k)?;
            out.push(".adopt(item, using: collections)", k)?;
        }
        _ => return Err(E::ProjectionMismatch),
    }
    out.push("\n", k)
}
