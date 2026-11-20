//! Exact source/helper template instantiation using explicit formal-order binder maps.
use super::super::semantic_inputs::SemanticInputs;
use super::super::{owner::Owned, *};
use crate::semantic::{
    request::*,
    target_resource::{DeclarationBodyV1, TargetResourceReadErrorV1 as R, wire::closed_wire::*},
};
use TargetBindingReadErrorV1 as E;
mod cleanup;
pub(in crate::semantic::target_binding_plan) mod conversion;
pub(in crate::semantic::target_binding_plan) fn argument_kind(
    value: &DeclArgument,
) -> Result<BindingArgumentKindV1, E> {
    match value {
        DeclArgument::Type(_) => Ok(BindingArgumentKindV1::Type),
        DeclArgument::Length(_) => Ok(BindingArgumentKindV1::Length),
        DeclArgument::CodecProfile(_) => Ok(BindingArgumentKindV1::CodecProfile),
        _ => Err(E::SignatureMismatch),
    }
}
fn selected<'a>(
    positions: &[u32],
    index: u32,
    args: &'a [DeclArgument],
) -> Result<&'a DeclArgument, E> {
    positions
        .get(index as usize)
        .and_then(|p| args.get(*p as usize))
        .ok_or(E::SignatureMismatch)
}
enum Task<'a> {
    Signature(&'a mut DeclSignature),
    Type(&'a mut DeclType),
    Argument(&'a mut DeclArgument),
}
pub(in crate::semantic::target_binding_plan) fn instantiate(
    template: &DeclSignature,
    key: &ConcreteBindingKeyV1,
    input: &BindingDeclarationInputV1<'_>,
    leaf: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<Owned<DeclSignature>, E> {
    if input.formal_order.len() != key.arguments.len()
        || input.type_arguments.len() != template.type_parameters.len()
        || input.length_arguments.len() != template.const_parameters.len()
        || input.profile_arguments.len() != template.codec_profile_parameters.len()
    {
        return Err(E::SignatureMismatch);
    }
    for (kind, arg) in input.formal_order.iter().zip(&key.arguments) {
        k.unit()?;
        if *kind != argument_kind(arg)? {
            return Err(E::SignatureMismatch);
        }
    }
    for (positions, kind) in [
        (input.type_arguments, BindingArgumentKindV1::Type),
        (input.length_arguments, BindingArgumentKindV1::Length),
        (input.profile_arguments, BindingArgumentKindV1::CodecProfile),
    ] {
        for (index, position) in positions.iter().enumerate() {
            k.unit()?;
            if input.formal_order.get(*position as usize) != Some(&kind) {
                return Err(E::SignatureMismatch);
            }
            for prior in &positions[..index] {
                k.unit()?;
                if prior == position {
                    return Err(E::SignatureMismatch);
                }
            }
        }
    }
    let cleanup = cleanup::reserve(template, key, input, k)?;
    let mut result = Owned::copy(template, k)?;
    result.cleanup = cleanup;
    let signature = result.get_mut();
    // Generic metadata is disposed iteratively rather than recursively cleared.
    let types = std::mem::take(&mut signature.type_parameters);
    let consts = std::mem::take(&mut signature.const_parameters);
    let profiles = std::mem::take(&mut signature.codec_profile_parameters);
    types.discard(&mut result.cleanup);
    consts.discard(&mut result.cleanup);
    profiles.discard(&mut result.cleanup);
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(result.get_mut()));
    while let Some(task) = tasks.pop() {
        k.unit()?;
        match task {
            Task::Signature(signature) => {
                if !signature.type_parameters.is_empty()
                    || !signature.const_parameters.is_empty()
                    || !signature.codec_profile_parameters.is_empty()
                {
                    return Err(E::SignatureMismatch);
                }
                if let Some(effects) = input.intrinsic_effects {
                    if !matches!(leaf, "AS/all" | "AS/race" | "AS/deadline")
                        || signature.call_mode != DeclCallMode::Async
                    {
                        return Err(E::SignatureMismatch);
                    }
                    let mut actual = Vec::new();
                    actual
                        .try_reserve_exact(effects.len())
                        .map_err(|_| R::Limit)?;
                    for effect in effects {
                        k.unit()?;
                        actual.push(k.copy(effect)?);
                    }
                    signature.effects = actual;
                }
                tasks.push(Task::Type(&mut signature.returns));
                for parameter in &mut signature.parameters {
                    k.unit()?;
                    tasks.push(Task::Type(&mut parameter.ty));
                }
            }
            Task::Type(ty) => match ty {
                DeclType::Parameter(index) => {
                    let DeclArgument::Type(value) =
                        selected(input.type_arguments, *index, &key.arguments)?
                    else {
                        return Err(E::SignatureMismatch);
                    };
                    *ty = k.copy(value)?;
                }
                DeclType::SelfType => {
                    *ty = k.copy(input.self_type.ok_or(E::SignatureMismatch)?)?;
                    #[cfg(test)]
                    super::super::owner::cleanup_observer::adopted(ty);
                }
                DeclType::Named { args, .. } => {
                    for arg in args {
                        k.unit()?;
                        tasks.push(Task::Argument(arg));
                    }
                }
                DeclType::Tuple(values) => {
                    for value in values {
                        k.unit()?;
                        tasks.push(Task::Type(value));
                    }
                }
                DeclType::Callable(signature) => tasks.push(Task::Signature(signature)),
            },
            Task::Argument(argument) => match argument {
                DeclArgument::Type(ty) => tasks.push(Task::Type(ty)),
                DeclArgument::LengthParameter(index) => {
                    let value = selected(input.length_arguments, *index, &key.arguments)?;
                    if !matches!(value, DeclArgument::Length(_)) {
                        return Err(E::SignatureMismatch);
                    }
                    *argument = k.copy(value)?;
                }
                DeclArgument::CodecProfileParameter(index) => {
                    let value = selected(input.profile_arguments, *index, &key.arguments)?;
                    if !matches!(value, DeclArgument::CodecProfile(_)) {
                        return Err(E::SignatureMismatch);
                    }
                    *argument = k.copy(value)?;
                }
                _ => {}
            },
        }
    }
    drop(tasks);
    let normalized = super::super::key::normalized_signature(result.get(), k)?;
    if !k.equal(normalized.get(), &key.signature)? {
        return Err(E::SignatureMismatch);
    }
    Ok(normalized)
}
pub(in crate::semantic::target_binding_plan) fn validate(
    instance: &BindingInstanceV1,
    row: &LeafDispositionV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let OperationIdentityV1::Declaration(symbol) = &instance.key.operation else {
        return Err(E::IdentityMismatch);
    };
    let SignatureBasisV1::DeclarationSignature(source) = &instance.signature_basis else {
        return Err(E::SignatureMismatch);
    };
    let expected = match (&row.disposition, &instance.key.finite_call) {
        (LeafDispositionKindV1::AssociatedDeclarationTemplate { .. }, _) => {
            super::declaration_association::validate_instance(instance, row, inputs, k)?
        }
        (
            LeafDispositionKindV1::CallableTemplate {
                declaration,
                signature,
            },
            FiniteCallV1::Ordinary,
        ) if k.equal(declaration, symbol)? => signature,
        (
            LeafDispositionKindV1::FiniteDeclarationTemplate {
                declaration,
                signature,
                kind,
            },
            finite,
        ) if k.equal(declaration, symbol)? => {
            let slot = match (kind, finite) {
                (DeclarationFiniteKindV1::SlotRequest, FiniteCallV1::SlotRequest(slot))
                | (DeclarationFiniteKindV1::SlotCancel, FiniteCallV1::SlotCancel(slot)) => slot,
                _ => return Err(E::IdentityMismatch),
            };
            if slot.kind != crate::semantic::graph::DeclarationKind::Slot {
                return Err(E::IdentityMismatch);
            }
            let resource = &inputs.view;
            if k.find(resource.declarations, slot, |d| &d.symbol)?
                .is_none()
            {
                return Err(R::MissingReference.into());
            }
            signature
        }
        _ => return Err(E::IdentityMismatch),
    };
    let conversion = if matches!(
        &row.disposition,
        LeafDispositionKindV1::CallableTemplate { .. }
    ) {
        conversion::mode(symbol, inputs, k)?
    } else {
        None
    };
    if conversion.is_none() && !k.equal(source, expected)? {
        return Err(E::SignatureMismatch);
    }
    let resource = &inputs.view;
    let declaration = k
        .find(resource.declarations, symbol, |d| &d.symbol)?
        .ok_or(R::MissingReference)?;
    let DeclarationBodyV1::Callable { signature } = &declaration.body else {
        return Err(E::SignatureMismatch);
    };
    if !k.equal(signature, source)? {
        return Err(E::SignatureMismatch);
    }
    let mut found = None;
    for input in inputs.declarations {
        k.unit()?;
        if k.equal(input.declaration, symbol)? {
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some(input);
        }
    }
    let input = found.ok_or(R::MissingReference)?;
    if let Some(mode) = conversion {
        conversion::validate(
            mode,
            instance,
            row,
            conversion::ConversionDeclaration {
                finite: expected,
                header: signature,
                declaration_origin: declaration.origin,
            },
            input,
            inputs,
            k,
        )?;
    }
    instantiate(source, &instance.key, input, &instance.leaf, k)?;
    let (_, contract) =
        super::super::closure::requirement(&instance.selection.requirement, inputs.helpers, k)?;
    let helper = k
        .find(&contract.symbols, &instance.selection.symbol_id, |s| &s.id)?
        .ok_or(R::HelperMismatch)?;
    if !k.equal(&helper.signature, &instance.selection.declaration)?
        || !k.contains(&contract.catalogue_leaves, &instance.leaf)?
    {
        return Err(R::HelperMismatch.into());
    }
    if conversion.is_some() {
        conversion::require_concrete(&helper.signature, &instance.key, k)?;
    } else {
        instantiate(&helper.signature, &instance.key, input, &instance.leaf, k)?;
    }
    match (&instance.selection.abi, &helper.abi) {
        (crate::semantic::target_types::BoundaryAbi::Native { contract }, Some(abi))
            if k.equal(contract, abi)? => {}
        (crate::semantic::target_types::BoundaryAbi::LanguageModule { contract }, None)
            if k.equal(contract, inputs.contract)? => {}
        _ => return Err(R::HelperMismatch.into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests;
