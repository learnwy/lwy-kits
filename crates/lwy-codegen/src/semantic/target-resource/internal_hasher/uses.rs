//! Non-value lookup and precise use-site confinement.
use super::super::{kernel::Kernel, wire::Wire, wire_write, *};
use super::admission::{Admitted, bodies};
use crate::semantic::{graph::*, request::*, target_types::*};
use TargetResourceReadErrorV1 as E;
pub(in crate::semantic) fn reference(body: &DefinitionBodyV1) -> &TargetTypeRefV1 {
    match body {
        DefinitionBodyV1::LibraryInstance { reference, .. }
        | DefinitionBodyV1::InternalHasherBorrow { reference, .. } => reference,
        DefinitionBodyV1::RequestNode { .. } => unreachable!("admitted support only"),
    }
}
pub(in crate::semantic) fn reject_symbols<T: Wire>(
    value: &T,
    symbol: &RenderSymbolId,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = k.bytes;
    wire_write::visit(value, bytes, k.work, &mut |value, work| {
        if let Some(actual) = value.as_any().downcast_ref::<RenderSymbolId>() {
            if (Kernel { work, bytes }).equal(actual, symbol)? {
                return Err(E::GraphInvalid);
            }
        }
        Ok(())
    })
}
/// Complete definition lookup is distinct from permission to use a value.
pub(in crate::semantic) fn non_value<'a>(
    reference: &TargetTypeRefV1,
    definitions: &'a [DefinitionV1],
    k: &mut Kernel<'_, '_>,
) -> Result<Option<&'a DefinitionBodyV1>, E> {
    for definition in definitions {
        k.unit()?;
        if let DefinitionBodyV1::InternalHasherBorrow {
            reference: actual, ..
        } = &definition.body
        {
            if k.equal(reference, actual)? {
                return Ok(Some(&definition.body));
            }
        }
    }
    Ok(None)
}
pub(in crate::semantic) fn reject_reference(
    value: &TargetTypeRefV1,
    definitions: &[DefinitionV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = k.bytes;
    wire_write::visit(value, bytes, k.work, &mut |value, work| {
        if let Some(reference) = value.as_any().downcast_ref::<TargetTypeRefV1>() {
            if non_value(reference, definitions, &mut Kernel { work, bytes })?.is_some() {
                return Err(E::GraphInvalid);
            }
        }
        Ok(())
    })
}
pub(in crate::semantic) fn signature(
    receiver: TypeId,
    role: ValueOperationRoleV1,
    member: Option<&str>,
    signature: &ConcreteTargetSignatureV1,
    request: &TypeEmissionRequest,
    definitions: &[DefinitionV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for (index, parameter) in signature.parameters.iter().enumerate() {
        k.unit()?;
        if non_value(&parameter.r#type, definitions, k)?.is_some() {
            if role != ValueOperationRoleV1::HashInternal
                || member.is_some()
                || index != 1
                || signature.parameters.len() != 2
                || parameter.ownership != Ownership::Borrow
                || signature.parameters[0].ownership != Ownership::Borrow
                || signature.parameters[0].r#type != TargetTypeRefV1::Graph(receiver)
                || signature.context != TargetContextV1::Call
                || signature.convention != TargetConventionV1::Leaf
                || signature.return_ownership != ReturnOwnership::Value
                || !unit(&signature.returns, request, definitions, k)?
            {
                return Err(E::ProjectionMismatch);
            }
        } else {
            reject_reference(&parameter.r#type, definitions, k)?;
        }
    }
    reject_reference(&signature.returns, definitions, k)?;
    if role == ValueOperationRoleV1::HashInternal {
        let Some(second) = signature.parameters.get(1) else {
            return Err(E::MissingReference);
        };
        if non_value(&second.r#type, definitions, k)?.is_none() {
            return Err(E::MissingReference);
        }
    }
    Ok(())
}
fn unit(
    reference: &TargetTypeRefV1,
    request: &TypeEmissionRequest,
    definitions: &[DefinitionV1],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    match reference {
        TargetTypeRefV1::Graph(id) => {
            let node = k
                .find(&request.graph.nodes, id, |n| &n.id)?
                .ok_or(E::MissingReference)?;
            Ok(match &node.shape {
                TypeShape::Scalar(ScalarKind::Unit) => true,
                TypeShape::Tuple(v) => v.is_empty(),
                _ => false,
            })
        }
        TargetTypeRefV1::Library { .. } => {
            for definition in definitions {
                k.unit()?;
                if let DefinitionBodyV1::LibraryInstance {
                    reference: actual,
                    shape,
                    ..
                } = &definition.body
                {
                    if k.equal(reference, actual)? {
                        return Ok(match shape {
                            ProjectedTypeShapeV1::Scalar(ScalarKind::Unit) => true,
                            ProjectedTypeShapeV1::Tuple(v) => v.is_empty(),
                            _ => false,
                        });
                    }
                }
            }
            Ok(false)
        }
    }
}
pub(in crate::semantic) fn api(
    resource: &TargetTypeResourceV1,
    admitted: &Admitted,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    bodies(&resource.definitions, admitted, k)?;
    for operation in &resource.api.operations {
        k.unit()?;
        signature(
            operation.type_id,
            operation.role,
            operation.member.as_deref(),
            &operation.signature,
            &resource.request,
            &resource.definitions,
            k,
        )?;
        if operation.role == ValueOperationRoleV1::HashInternal
            && operation.visibility != TargetVisibilityV1::CompilerPrivate
        {
            return Err(E::SymbolMismatch);
        }
    }
    for body in &admitted.bodies {
        let DefinitionBodyV1::InternalHasherBorrow {
            reference,
            argument_issuer,
            ..
        } = body
        else {
            return Err(E::Encoding);
        };
        let mut used = false;
        for (index, operation) in resource.api.operations.iter().enumerate() {
            k.unit()?;
            if operation.role == ValueOperationRoleV1::HashInternal
                && operation
                    .signature
                    .parameters
                    .get(1)
                    .is_some_and(|p| p.ownership == Ownership::Borrow)
            {
                if k.equal(&operation.signature.parameters[1].r#type, reference)? {
                    let link = resource
                        .operation_links
                        .get(index)
                        .ok_or(E::MissingReference)?;
                    let symbol = resource
                        .symbol_bindings
                        .get(link.symbol as usize)
                        .ok_or(E::MissingReference)?;
                    if !k.contains(&symbol.helpers, argument_issuer)? {
                        return Err(E::HelperMismatch);
                    }
                    used = true;
                }
            }
        }
        if !used {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
