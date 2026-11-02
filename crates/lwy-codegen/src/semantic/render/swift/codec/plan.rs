//! Reuse the one metered public schema projection and keep original type/schema domains.
use super::*;
pub(in crate::semantic::render::swift) fn prepare(
    request: &TypeEmissionRequest,
    range: &[RangeProtocolBindingV1],
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<Recipe>, E> {
    k.admit_items(request.codecs.len() as u64)?;
    let mut plans = Vec::new();
    plans
        .try_reserve_exact(request.codecs.len())
        .map_err(|_| E::Limit)?;
    for index in 0..request.codecs.len() {
        k.unit()?;
        let projection = crate::semantic::target_resource::plan_codec_projection_with_kernel_v1(
            request, range, index, k,
        )?;
        for prefix in [
            "LwyCodec",
            "LwyCodecRecipe",
            "lwy_codec_schema",
            "lwy_codec_identity",
        ] {
            let name = text::string(k, |out, k| {
                token(prefix, projection.request_index, None, out, k)
            })?;
            names::checked(name, limit)?;
        }
        let nodes = reached(request, projection.root, k)?;
        for id in &nodes {
            k.unit()?;
            let n = node(request, *id, k)?;
            // A schema is not a per-execution nominal owner or a private factory grant.
            // Those shapes remain required until their actual public run association exists.
            if !supported(&n.shape) {
                return Err(E::ProjectionMismatch);
            }
            for prefix in ["cache", "lwy_codec_item", "lwy_codec_body"] {
                let name = text::string(k, |out, k| {
                    token(prefix, projection.request_index, Some(*id), out, k)
                })?;
                names::checked(name, limit)?;
            }
        }
        plans.push(Recipe { projection, nodes });
    }
    Ok(plans)
}
fn supported(shape: &TypeShape) -> bool {
    match shape {
        TypeShape::Scalar(kind) => *kind != ScalarKind::Regex,
        TypeShape::Tuple(ids) => ids.len() == 2,
        TypeShape::Array { .. }
        | TypeShape::List(_)
        | TypeShape::Option(_)
        | TypeShape::Nullable(_)
        | TypeShape::Presence(_)
        | TypeShape::Result { .. }
        | TypeShape::Outcome { .. }
        | TypeShape::Range(_) => true,
        _ => false,
    }
}
fn reached(
    request: &TypeEmissionRequest,
    root: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<TypeId>, E> {
    let capacity = request.graph.nodes.len();
    k.admit_items((capacity as u64).checked_mul(2).ok_or(E::Limit)?)?;
    let mut seen = Vec::new();
    seen.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    let mut pending = Vec::new();
    pending.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    pending.push(root);
    while let Some(id) = pending.pop() {
        k.unit()?;
        seen.push(id);
        children(&node(request, id, k)?.shape, |child| {
            if k.find(&seen, &child, |v| v)?.is_none() && k.find(&pending, &child, |v| v)?.is_none()
            {
                pending.push(child);
            }
            Ok(())
        })?;
    }
    k.sort(&mut seen, |id| id)?;
    Ok(seen)
}
pub(super) fn children(
    shape: &TypeShape,
    mut visit: impl FnMut(TypeId) -> Result<(), E>,
) -> Result<(), E> {
    match shape {
        TypeShape::Tuple(ids) => {
            for id in ids {
                visit(*id)?;
            }
        }
        TypeShape::Array { element, .. }
        | TypeShape::List(element)
        | TypeShape::Set(element)
        | TypeShape::Option(element)
        | TypeShape::Nullable(element)
        | TypeShape::Presence(element)
        | TypeShape::Range(element)
        | TypeShape::Newtype {
            underlying: element,
            ..
        } => visit(*element)?,
        TypeShape::Map { key: a, value: b }
        | TypeShape::Result { ok: a, error: b }
        | TypeShape::Outcome {
            success: a,
            error: b,
        } => {
            visit(*a)?;
            visit(*b)?;
        }
        TypeShape::Record { fields, .. } => {
            for field in fields {
                visit(field.ty)?;
            }
        }
        TypeShape::Union { cases, .. } => {
            for case in cases {
                for field in &case.fields {
                    visit(field.ty)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}
