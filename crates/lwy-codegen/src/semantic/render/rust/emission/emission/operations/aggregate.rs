//! Logical aggregate operations joined to the actual typed construction methods.
use super::*;
pub(super) fn plan(
    r: &TypeEmissionRequest,
    aggregates: &[crate::semantic::render::rust::RustConstructionV1],
    out: &mut Output,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for frame in aggregates {
        k.unit()?;
        if frame.member.is_some() || frame.projection {
            continue;
        }
        let node = rep::node(r, frame.ty, k)?;
        let mut parameters = Vec::new();
        if let TypeShape::Tuple(items) = &node.shape {
            k.admit_items(items.len() as u64)?;
            parameters
                .try_reserve_exact(items.len())
                .map_err(|_| E::Limit)?;
            for child in items {
                parameters.push((
                    *child,
                    if rep::stored(rep::node(r, *child, k)?) {
                        Ownership::Borrow
                    } else {
                        Ownership::Value
                    },
                ));
            }
        }
        let target = k.copy(&frame.finish.0)?;
        out.symbol(frame.ty, SymbolRole::Constructor, None, &target, k)?;
        out.operation(
            frame.ty,
            ValueOperationRoleV1::Make,
            None,
            target,
            &parameters,
            frame.ty,
            rep::stored(node),
            TargetContextV1::Call,
            k,
        )?;
        // The concrete ordinary arguments live in the actual typed construction context.
        // Homogeneous inputs are counted/staged through its recorded repeated method.
        let actual = out.operations.last_mut().ok_or(E::MissingReference)?;
        actual.signature.convention = TargetConventionV1::RuntimeIntrinsic;
        actual.visibility = TargetVisibilityV1::CompilerPrivate;
    }
    Ok(())
}
