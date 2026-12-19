//! Exact nominal identity and original declaration checks.
use super::*;

pub(super) fn validate_values_with<T: super::super::super::wire::Wire>(
    value: &T,
    declarations: DeclarationLookup<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = k.bytes;
    wire_write::visit(value, bytes, k.work, &mut |value, work| {
        if let Some(symbol) = value.as_any().downcast_ref::<RenderSymbolId>() {
            let mut k = Kernel {
                work: &mut *work,
                bytes,
            };
            let _ = declarations.find(symbol, &mut k)?;
        }
        if let Some(identity) = value.as_any().downcast_ref::<ConcreteTypeIdentity>() {
            let mut k = Kernel {
                work: &mut *work,
                bytes,
            };
            arity(
                declarations,
                &identity.declaration,
                identity.type_arguments.len(),
                identity.const_arguments.len(),
                &identity.argument_order,
                &mut k,
            )?;
        }
        if let Some(identity) = value
            .as_any()
            .downcast_ref::<ProjectedIdentityV1<DefinitionIdV1>>()
        {
            let mut k = Kernel {
                work: &mut *work,
                bytes,
            };
            arity(
                declarations,
                &identity.declaration,
                identity.type_arguments.len(),
                identity.const_arguments.len(),
                &identity.argument_order,
                &mut k,
            )?;
        }
        if let Some(identity) = value
            .as_any()
            .downcast_ref::<ProjectedIdentityV1<TargetTypeRefV1>>()
        {
            let mut k = Kernel {
                work: &mut *work,
                bytes,
            };
            arity(
                declarations,
                &identity.declaration,
                identity.type_arguments.len(),
                identity.const_arguments.len(),
                &identity.argument_order,
                &mut k,
            )?;
        }
        if let Some(conversion) = value.as_any().downcast_ref::<NewtypeConversion>() {
            let mut k = Kernel {
                work: &mut *work,
                bytes,
            };
            for symbol in [&conversion.to_wire, &conversion.from_wire] {
                if !matches!(
                    declarations.find(symbol, &mut k)?.body,
                    DeclarationBodyV1::Callable { .. }
                ) {
                    return Err(E::GraphInvalid);
                }
            }
        }
        if let Some(TargetTypeRefV1::Library {
            declaration,
            arguments,
        }) = value.as_any().downcast_ref::<TargetTypeRefV1>()
        {
            let mut k = Kernel {
                work: &mut *work,
                bytes,
            };
            let DeclarationBodyV1::Type {
                type_parameters,
                codec_profile_parameters,
                ..
            } = &declarations.find(declaration, &mut k)?.body
            else {
                return Err(E::GraphInvalid);
            };
            // This public reference carries type arguments only. A Codec binder
            // needs a graph nominal with its exact retained argument order.
            if type_parameters.len() != arguments.len() || !codec_profile_parameters.is_empty() {
                return Err(E::GraphInvalid);
            }
        }
        Ok(())
    })
}
fn arity(
    declarations: DeclarationLookup<'_>,
    symbol: &RenderSymbolId,
    types: usize,
    consts: usize,
    order: &[NominalArgumentV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let DeclarationBodyV1::Type {
        type_parameters,
        const_parameters,
        codec_profile_parameters,
    } = &declarations.find(symbol, k)?.body
    else {
        return Err(E::GraphInvalid);
    };
    k.admit_items((order.len() as u64).saturating_mul(2))?;
    let profiles = order
        .iter()
        .filter(|slot| matches!(slot, NominalArgumentV1::Codec(_)))
        .count();
    if !nominal_arguments_valid(order, types, consts)
        || type_parameters.len() != types
        || const_parameters.len() != consts
        || codec_profile_parameters.len() != profiles
    {
        return Err(E::GraphInvalid);
    }
    Ok(())
}
