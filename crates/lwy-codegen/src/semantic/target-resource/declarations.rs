//! Total symbol/declaration closure and local generic binder checks.
use super::{kernel::Kernel, wire_write, *};
use crate::semantic::{graph::*, request::*, target_types::*};
use TargetResourceReadErrorV1 as E;
pub(super) fn find<'a>(
    declarations: &'a [DeclarationBindingV1],
    symbol: &RenderSymbolId,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a DeclarationBindingV1, E> {
    for declaration in declarations {
        k.unit()?;
        if k.equal(&declaration.symbol, symbol)? {
            return Ok(declaration);
        }
    }
    Err(E::MissingReference)
}
pub(super) fn signature(
    signature: &DeclSignature,
    declarations: &[DeclarationBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    super::declaration_expressions::signature(signature, declarations, false, k)
}
pub(super) fn validate(resource: &TargetTypeResourceV1, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    k.canonical(&resource.declarations, |declaration| &declaration.symbol)?;
    for contract in &resource.request.helper_contracts {
        for symbol in &contract.symbols {
            signature(&symbol.signature, &resource.declarations, k).map_err(|error| {
                if error == E::Limit {
                    error
                } else {
                    E::HelperMismatch
                }
            })?;
        }
    }
    for import in &resource.helper_imports {
        signature(&import.declaration, &resource.declarations, k).map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::HelperMismatch
            }
        })?;
    }
    for binding in &resource.range_bindings {
        for (symbol, expected) in [
            (&binding.to_wire, &binding.to_wire_signature),
            (&binding.from_wire, &binding.from_wire_signature),
        ] {
            let declaration = find(&resource.declarations, symbol, k).map_err(|error| {
                if error == E::Limit {
                    error
                } else {
                    E::RangeMismatch
                }
            })?;
            let DeclarationBodyV1::Callable { signature } = &declaration.body else {
                return Err(E::RangeMismatch);
            };
            if !k.equal(signature, expected)? {
                return Err(E::RangeMismatch);
            }
        }
    }
    native_exports(&resource.request, &resource.declarations, k)?;
    bodies(&resource.declarations, k)?;
    validate_values(resource, &resource.declarations, k)
}
pub(super) fn validate_values<T: super::wire::Wire>(
    value: &T,
    declarations: &[DeclarationBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = k.bytes;
    wire_write::visit(value, bytes, k.work, &mut |value, work| {
        if let Some(symbol) = value.as_any().downcast_ref::<RenderSymbolId>() {
            let mut k = Kernel {
                work: &mut *work,
                bytes,
            };
            let _ = find(declarations, symbol, &mut k)?;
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
                    find(declarations, symbol, &mut k)?.body,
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
                type_parameters, ..
            } = &find(declarations, declaration, &mut k)?.body
            else {
                return Err(E::GraphInvalid);
            };
            if type_parameters.len() != arguments.len() {
                return Err(E::GraphInvalid);
            }
        }
        Ok(())
    })
}
fn arity(
    declarations: &[DeclarationBindingV1],
    symbol: &RenderSymbolId,
    types: usize,
    consts: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let DeclarationBodyV1::Type {
        type_parameters,
        const_parameters,
        codec_profile_parameters,
    } = &find(declarations, symbol, k)?.body
    else {
        return Err(E::GraphInvalid);
    };
    if type_parameters.len() != types
        || const_parameters.len() != consts
        || !codec_profile_parameters.is_empty()
    {
        return Err(E::GraphInvalid);
    }
    Ok(())
}

pub(super) fn validate_bodies(
    declarations: &[DeclarationBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.canonical(declarations, |declaration| &declaration.symbol)?;
    bodies(declarations, k)
}
fn bodies(declarations: &[DeclarationBindingV1], k: &mut Kernel<'_, '_>) -> Result<(), E> {
    for declaration in declarations {
        k.unit()?;
        match &declaration.body {
            DeclarationBodyV1::Type {
                type_parameters,
                const_parameters,
                codec_profile_parameters,
            } => {
                if matches!(
                    declaration.symbol.kind,
                    DeclarationKind::Function | DeclarationKind::Method
                ) {
                    return Err(E::GraphInvalid);
                }
                super::declaration_expressions::bounds(
                    type_parameters,
                    const_parameters,
                    codec_profile_parameters,
                    declaration.symbol.kind == DeclarationKind::Trait,
                    declarations,
                    k,
                )?;
            }
            DeclarationBodyV1::Callable { signature } => {
                if !matches!(
                    declaration.symbol.kind,
                    DeclarationKind::Function | DeclarationKind::Method | DeclarationKind::Case
                ) {
                    return Err(E::GraphInvalid);
                }
                super::declaration_expressions::signature(
                    signature,
                    declarations,
                    declaration.symbol.kind == DeclarationKind::Method,
                    k,
                )?;
            }
            DeclarationBodyV1::IdentityOnly => {}
        }
    }
    Ok(())
}

pub(super) fn native_exports(
    request: &TypeEmissionRequest,
    declarations: &[DeclarationBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for export in &request.native_exports {
        if !matches!(
            find(declarations, &export.function, k)?.body,
            DeclarationBodyV1::Callable { .. }
        ) {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
