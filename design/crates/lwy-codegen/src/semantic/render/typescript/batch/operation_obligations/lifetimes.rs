//! Lifetime and selected Codec obligations originate in the request, not output tables.
use super::*;

pub(in crate::semantic::render::typescript) fn ordinary(shape: &TypeShape) -> bool {
    matches!(
        shape,
        TypeShape::Scalar(
            ScalarKind::BigInt
                | ScalarKind::Decimal
                | ScalarKind::String
                | ScalarKind::Bytes
                | ScalarKind::Regex
                | ScalarKind::Json
        ) | TypeShape::Array { .. }
            | TypeShape::List(_)
            | TypeShape::Map { .. }
            | TypeShape::Set(_)
            | TypeShape::Nullable(_)
            | TypeShape::Presence(_)
            | TypeShape::Callable(_)
            | TypeShape::Record { .. }
            | TypeShape::Enum { .. }
            | TypeShape::Union { .. }
            | TypeShape::Newtype { .. }
    ) || matches!(shape, TypeShape::Tuple(elements) if !elements.is_empty())
}
pub(in crate::semantic::render::typescript) fn check(
    request: &TypeEmissionRequest,
    definitions: &[OperationFact<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for node in &request.graph.nodes {
        owner.unit()?;
        let envelope = matches!(
            node.shape,
            TypeShape::Option(_) | TypeShape::Result { .. } | TypeShape::Outcome { .. }
        );
        let affine = if envelope {
            affine_success(node.id, node.origin, request, owner)?
        } else {
            matches!(
                node.shape,
                TypeShape::Task { .. } | TypeShape::Resource(_) | TypeShape::Stream { .. }
            )
        };
        if ordinary(&node.shape) || (envelope && !affine) {
            require(node.id, Role::Clone, None, node.origin, definitions, owner)?;
            require(
                node.id,
                Role::Release,
                None,
                node.origin,
                definitions,
                owner,
            )?;
        }
        if affine {
            for role in [Role::AffineMove, Role::AffineBorrow, Role::AffineDispose] {
                require(node.id, role, None, node.origin, definitions, owner)?;
            }
        }
        if matches!(node.shape, TypeShape::Callable(_)) {
            require(
                node.id,
                Role::CallableBind,
                None,
                node.origin,
                definitions,
                owner,
            )?;
            require(
                node.id,
                Role::CallableEntry,
                None,
                node.origin,
                definitions,
                owner,
            )?;
        }
        let mut codec_count = 0usize;
        for codec in &request.codecs {
            owner.unit()?;
            if codec.root == node.id {
                codec_count += 1;
            }
        }
        for role in [
            Role::CodecEncode,
            Role::CodecDecode,
            Role::CodecToJson,
            Role::CodecFromJson,
            Role::CodecSchema,
            Role::CodecIdentity,
        ] {
            let mut actual = 0usize;
            for definition in definitions {
                owner.unit()?;
                if definition.type_id == node.id && definition.role == role {
                    if definition.origin != node.origin {
                        return owner
                            .reject(rejected(node.origin, RenderRejectCode::ContractMismatch));
                    }
                    actual += 1;
                }
            }
            // Final assembly independently joins each actual operation to its exact
            // CodecIdentity. This pre-emission check also rejects losing an entire
            // named codec from both required and observed operation tables.
            if actual < codec_count {
                return owner.reject(rejected(node.origin, RenderRejectCode::GraphInvalid));
            }
        }
    }
    Ok(())
}

fn affine_success(
    id: TypeId,
    origin: OriginId,
    request: &TypeEmissionRequest,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    let mut current = id;
    // A repeated success edge without an affine terminal is an ordinary recursive
    // envelope. A bounded walk avoids recursive disposal or a second graph owner.
    for _ in 0..=request.graph.nodes.len() {
        let mut selected = None;
        for node in &request.graph.nodes {
            owner.unit()?;
            if node.id == current {
                selected = Some(node);
                break;
            }
        }
        let Some(node) = selected else {
            return owner.reject(rejected(origin, RenderRejectCode::GraphInvalid));
        };
        current = match node.shape {
            TypeShape::Option(value) => value,
            TypeShape::Result { ok, .. } => ok,
            TypeShape::Outcome { success, .. } => success,
            TypeShape::Task { .. } | TypeShape::Resource(_) | TypeShape::Stream { .. } => {
                return Ok(true);
            }
            _ => return Ok(false),
        };
    }
    Ok(false)
}
