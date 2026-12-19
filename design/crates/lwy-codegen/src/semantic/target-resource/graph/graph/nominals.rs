//! Nominal declaration/formal identity checks on the original resource work.
use super::*;

pub(super) fn validate(nodes: &[TypeNode], k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let mut nominal: Vec<(Vec<u8>, &[NominalArgumentV1])> = Vec::new();
    k.work
        .admit_items(nodes.len() as u64)
        .map_err(|_| E::Limit)?;
    nominal
        .try_reserve_exact(nodes.len())
        .map_err(|_| E::Limit)?;
    for node in nodes {
        k.unit()?;
        let Some(identity) = node.shape.identity() else {
            continue;
        };
        k.work
            .admit_items(identity.argument_order.len() as u64)
            .map_err(|_| E::Limit)?;
        if !nominal_arguments_valid(
            &identity.argument_order,
            identity.type_arguments.len(),
            identity.const_arguments.len(),
        ) {
            return Err(E::GraphInvalid);
        }
        if matches!(node.shape, TypeShape::LibraryOpaque { .. }) {
            k.work
                .admit_items(identity.argument_order.len() as u64)
                .map_err(|_| E::Limit)?;
            if identity
                .argument_order
                .iter()
                .any(|slot| matches!(slot, NominalArgumentV1::Codec(_)))
            {
                return Err(E::GraphInvalid);
            }
        }
        let key = k.key(&identity.declaration)?;
        for (old, prior) in &nominal {
            k.unit()?;
            if k.work
                .compare_bytes(old, &key)
                .map_err(|_| E::Limit)?
                .is_eq()
            {
                k.work
                    .admit_items(prior.len() as u64)
                    .map_err(|_| E::Limit)?;
                if !same_nominal_formals(prior, &identity.argument_order) {
                    return Err(E::GraphInvalid);
                }
            }
        }
        nominal.push((key, &identity.argument_order));
        let expected = match node.shape {
            TypeShape::Record { .. } => Some(DeclarationKind::Record),
            TypeShape::Enum { .. } => Some(DeclarationKind::Enum),
            TypeShape::Union { .. } => Some(DeclarationKind::Union),
            TypeShape::Newtype { .. } => Some(DeclarationKind::Newtype),
            _ => None,
        };
        if expected.is_some_and(|expected| identity.declaration.kind != expected) {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
