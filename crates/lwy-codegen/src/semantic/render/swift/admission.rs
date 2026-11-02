//! Reject unavailable selected operations before producing any Swift artifacts.
use super::{package, rejection};
use crate::semantic::{
    graph::*, request::*, target_resource::closed_wire::Kernel, target_types::*, validate::*,
};

pub(super) fn validate(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    support: &[crate::semantic::target_resource::SupportTypeDefinitionV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), RenderRejected> {
    if request.dialect != Dialect::Swift {
        return Err(rejection::resource(
            crate::semantic::target_resource::TargetResourceReadErrorV1::RequestMismatch,
        ));
    }
    package::validate(&options.package, k).map_err(rejection::resource)?;
    for module in &request.module_names {
        k.unit().map_err(rejection::resource)?;
        if module.target.len() != 1
            || !k
                .equal(&module.target[0], &options.package.package.public_entry)
                .map_err(rejection::resource)?
        {
            return Err(rejection::incomplete(
                "Swift multi-component/multi-product module mapping emission is not implemented",
                None,
            ));
        }
    }
    if !request.native_exports.is_empty() || !options.layouts.is_empty() {
        return Err(rejection::missing(
            "APP public Swift typed native/context/frame adapter is required",
            None,
        ));
    }
    if !request.codecs.is_empty() {
        return Err(rejection::incomplete(
            "Swift selected codec operation indexes require the original C/CoreJson invocation and complete Library support joins; ordinary codec recipes grant no Source factory authority",
            None,
        ));
    }
    let mut unit = false;
    let mut boolean = false;
    let mut equal = false;
    let mut needs_unit = false;
    for node in &request.graph.nodes {
        k.unit().map_err(rejection::resource)?;
        unit |= matches!(node.shape, TypeShape::Scalar(ScalarKind::Unit));
        boolean |= matches!(node.shape, TypeShape::Scalar(ScalarKind::Bool));
        needs_unit |= !matches!(node.shape, TypeShape::Scalar(ScalarKind::Never));
        match &node.shape {
            TypeShape::Scalar(_) => {}
            TypeShape::Range(integer) => {
                let integer = k
                    .find(&request.graph.nodes, integer, |node| &node.id)
                    .map_err(rejection::resource)?;
                if !integer.is_some_and(|node| matches!(node.shape, TypeShape::Scalar(kind) if super::scalar::fixed_integer(kind))) {
                    return Err(rejection::resource(crate::semantic::target_resource::TargetResourceReadErrorV1::RangeMismatch));
                }
            }
            TypeShape::Record { .. }
            | TypeShape::Enum { .. }
            | TypeShape::Union { .. }
            | TypeShape::Newtype { .. } => {}
            TypeShape::Tuple(fields) if fields.is_empty() || fields.len() == 2 => {}
            TypeShape::List(_)
            | TypeShape::Option(_)
            | TypeShape::Nullable(_)
            | TypeShape::Presence(_)
            | TypeShape::Result { .. }
            | TypeShape::Outcome { .. } => {}
            TypeShape::Array { .. } => {}
            TypeShape::Tuple(_) => {
                return Err(rejection::incomplete(
                    "Swift concrete arbitrary tuple identity wrapper and typed operation emission is required",
                    Some(node.origin),
                ));
            }
            TypeShape::Map { .. } | TypeShape::Set(_) => {
                return Err(rejection::missing(
                    "Swift keyed aggregate emission requires the actual approved private Hash callable and engine loan adapter",
                    Some(node.origin),
                ));
            }
            TypeShape::Callable(_)
            | TypeShape::Task { .. }
            | TypeShape::Resource(_)
            | TypeShape::Stream { .. }
            | TypeShape::RuntimeToken { .. }
            | TypeShape::LibraryOpaque { .. } => {
                return Err(rejection::missing(
                    "APP public Swift generated typed entry, affine slot and original-owner continuation ports are required",
                    Some(node.origin),
                ));
            }
            TypeShape::Codec { .. } => {
                return Err(rejection::incomplete(
                    "Swift Codec value clone/release requires the original Memory/Work metadata owner and per-execution Source factory association",
                    Some(node.origin),
                ));
            }
        }
        // Eligibility has already run through the shared preparation. Availability
        // is a different question: a selected derive cannot silently disappear.
        for derive in &node.derives {
            k.unit().map_err(rejection::resource)?;
            equal |= derive.protocol == "Eq";
            if derive.protocol != "Eq" || !equatable(&node.shape) {
                return Err(rejection::missing(
                    "Swift selected derive requires its concrete public APP operation adapter",
                    Some(node.origin),
                ));
            }
        }
        for child in super::representation::children(&node.shape)
            .into_iter()
            .flatten()
        {
            let child = k.find(&request.graph.nodes, &child, |node| &node.id).map_err(rejection::resource)?
                .ok_or_else(|| rejection::resource(crate::semantic::target_resource::TargetResourceReadErrorV1::MissingReference))?;
            if matches!(child.shape, TypeShape::Range(_)) {
                return Err(rejection::missing(
                    "APP public typed CoreItem<LRange<I>> projection to validated LRange<I> is required; public packing already exists",
                    Some(child.origin),
                ));
            }
            if matches!(child.shape, TypeShape::Scalar(ScalarKind::Regex)) {
                return Err(rejection::missing(
                    "APP public typed CoreItem<CoreRegex> boxing/projection is required",
                    Some(child.origin),
                ));
            }
        }
    }
    unit |= super::support::scalar_reference(ScalarKind::Unit, support, k)
        .map_err(rejection::resource)?
        .is_some();
    boolean |= super::support::scalar_reference(ScalarKind::Bool, support, k)
        .map_err(rejection::resource)?
        .is_some();
    if !unit && needs_unit {
        return Err(rejection::incomplete(
            "Swift release signature support closure without an original Graph(Unit) reference is not implemented",
            None,
        ));
    }
    if equal && !boolean {
        return Err(rejection::incomplete(
            "Swift equality signature support closure without an original Graph(Bool) reference is not implemented",
            None,
        ));
    }
    super::nominal::validate(request, support, options.package.symbol_limit, k)?;
    Ok(())
}

pub(super) fn equatable(shape: &TypeShape) -> bool {
    matches!(
        shape,
        TypeShape::Range(_)
            | TypeShape::Scalar(
                ScalarKind::Bool
                    | ScalarKind::Unit
                    | ScalarKind::Int8
                    | ScalarKind::Int16
                    | ScalarKind::Int32
                    | ScalarKind::Int64
                    | ScalarKind::UInt8
                    | ScalarKind::UInt16
                    | ScalarKind::UInt32
                    | ScalarKind::UInt64
                    | ScalarKind::Scalar
                    | ScalarKind::String
                    | ScalarKind::Bytes
                    | ScalarKind::Duration
            )
    )
}
