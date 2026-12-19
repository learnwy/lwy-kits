//! Independent relation admission before dense allocation.
use super::super::super::{wire::Cleanup, wire::Wire, *};
use super::super::Kernel;
use super::{reference, reject_symbols};
use crate::semantic::{graph::*, request::*, target_types::*};
use TargetResourceReadErrorV1 as E;
pub(in crate::semantic) struct Admitted {
    pub bodies: Vec<DefinitionBodyV1>,
    cleanup: Cleanup,
}
impl Drop for Admitted {
    fn drop(&mut self) {
        std::mem::take(&mut self.bodies).discard(&mut self.cleanup);
    }
}
fn revision(value: &Revision, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if value.component.is_empty() || value.major == 0 || value.content.0.len() != 64 {
        return Err(E::HelperMismatch);
    }
    for byte in value.content.0.bytes() {
        k.unit()?;
        if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
            return Err(E::HelperMismatch);
        }
    }
    for byte in value.component.bytes() {
        k.unit()?;
        if !byte.is_ascii_alphanumeric() && !b"._-/:@".contains(&byte) {
            return Err(E::HelperMismatch);
        }
    }
    Ok(())
}
pub(in crate::semantic) fn issuer(
    request: &TypeEmissionRequest,
    binding: &TargetHelperBindingV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    revision(&binding.contract, k)?;
    super::super::super::codec::helpers::requirement(
        &binding.requirement,
        &request.helper_contracts,
        k,
    )?;
    let contract = k
        .find(
            &request.helper_contracts,
            &binding.requirement.contract_id,
            |c| &c.id,
        )?
        .ok_or(E::HelperMismatch)?;
    let symbol = k
        .find(&contract.symbols, &binding.symbol_id, |s| &s.id)?
        .ok_or(E::HelperMismatch)?;
    if !k.contains(&binding.requirement.symbols, &binding.symbol_id)?
        || !k.equal(&binding.declaration, &symbol.signature)?
        || !k.equal(&binding.target.package.public_entry, &contract.public_entry)?
    {
        return Err(E::HelperMismatch);
    }
    match (&binding.abi, &symbol.abi) {
        (BoundaryAbi::LanguageModule { contract }, None)
            if k.equal(contract, &binding.contract)? => {}
        (BoundaryAbi::Native { contract }, Some(abi)) if k.equal(contract, abi)? => {}
        _ => return Err(E::HelperMismatch),
    }
    k.ident(&binding.target.name)?;
    if binding.target.module.is_empty() {
        return Err(E::HelperMismatch);
    }
    for part in &binding.target.module {
        k.ident(part)?;
    }
    Ok(())
}
/// Validate borrowed authority before allocating the dense closure or any owned relation.
pub(in crate::semantic) fn admit(
    request: &TypeEmissionRequest,
    declarations: &[DeclarationBindingV1],
    binding: &TargetRequestBindingV1,
    profile: Option<&ProfileId>,
    input: Option<&InternalHasherSupportInputsV1<'_>>,
    structural: Option<&TargetRenderOptionsV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<Admitted, E> {
    let Some(input) = input else {
        return Ok(Admitted {
            bodies: Vec::new(),
            cleanup: Cleanup::new(0)?,
        });
    };
    let context = input.admission;
    if input.selected.is_empty()
        || !k.equal(context.binding, binding)?
        || !k.equal(&context.profile.revision, &binding.profile)?
        || context.profile.id.is_empty()
    {
        return Err(E::RequestMismatch);
    }
    if let Some(profile) = profile {
        if !k.equal(context.profile, profile)? {
            return Err(E::RequestMismatch);
        }
    }
    for (index, approval) in context.approved.iter().enumerate() {
        k.unit()?;
        for prior in &context.approved[..index] {
            if k.equal(&prior.declaration.symbol, &approval.declaration.symbol)? {
                return Err(E::DuplicateKey);
            }
        }
    }
    let mut capacity = 0usize;
    for (index, selection) in input.selected.iter().enumerate() {
        k.unit()?;
        for prior in &input.selected[..index] {
            if k.equal(prior.declaration, selection.declaration)? {
                return Err(E::DuplicateKey);
            }
        }
        let mut approved = None;
        for approval in context.approved {
            k.unit()?;
            if k.equal(&approval.declaration.symbol, selection.declaration)? {
                approved = Some(approval);
            }
        }
        let approval = approved.ok_or(E::HelperMismatch)?;
        let declaration =
            super::super::super::graph::declarations::find(declarations, selection.declaration, k)?;
        if !k.equal(declaration, approval.declaration)?
            || declaration.origin != selection.origin
            || !k.equal(
                selection.representation_contract,
                approval.representation_contract,
            )?
        {
            return Err(E::RequestMismatch);
        }
        match &declaration.body {
            DeclarationBodyV1::Type {
                type_parameters,
                const_parameters,
                codec_profile_parameters,
            } if type_parameters.is_empty()
                && const_parameters.is_empty()
                && codec_profile_parameters.is_empty()
                && !matches!(
                    declaration.symbol.kind,
                    DeclarationKind::Function | DeclarationKind::Method
                ) => {}
            _ => return Err(E::GraphInvalid),
        }
        k.find(&request.origins.entries, &selection.origin, |o| &o.id)?
            .ok_or(E::MissingReference)?;
        revision(selection.representation_contract, k)?;
        let issuer = approval.argument_issuer;
        if !k.equal(
            &selection.argument_issuer.contract_id,
            &issuer.requirement.contract_id,
        )? || !k.equal(
            &selection.argument_issuer.revision,
            &issuer.requirement.revision,
        )? || !k.equal(&selection.argument_issuer.symbol, &issuer.symbol_id)?
        {
            return Err(E::HelperMismatch);
        }
        self::issuer(request, issuer, k)?;
        if let Some(options) = structural {
            if !k.equal(&issuer.target.package, &options.package.package)?
                && !k.contains(&options.package.dependencies, &issuer.target.package)?
            {
                return Err(E::HelperMismatch);
            }
            let mut found = 0;
            for candidate in &options.bindings {
                k.unit()?;
                if k.equal(candidate, issuer)? {
                    found += 1;
                }
            }
            for opaque in &options.opaque {
                k.unit()?;
                #[cfg(test)]
                super::scan_observer::visit(k);
                for candidate in &opaque.operations {
                    k.unit()?;
                    if k.equal(candidate, issuer)? {
                        found += 1;
                    }
                }
            }
            if found != 1 {
                return Err(E::HelperMismatch);
            }
        }
        // An original graph nominal cannot claim this non-value declaration.
        reject_symbols(&request.graph, selection.declaration, k)?;
        capacity = capacity
            .checked_add(k.encoded_len(selection.declaration)?)
            .ok_or(E::Limit)?;
        capacity = capacity
            .checked_add(k.encoded_len(selection.argument_issuer)?)
            .ok_or(E::Limit)?;
        capacity = capacity
            .checked_add(k.encoded_len(selection.representation_contract)?)
            .ok_or(E::Limit)?;
    }
    capacity = capacity
        .checked_mul(2)
        .and_then(|n| n.checked_add(input.selected.len().checked_mul(32)?))
        .ok_or(E::Limit)?;
    k.work.admit_items(capacity as u64).map_err(|_| E::Limit)?;
    let mut result = Admitted {
        bodies: Vec::new(),
        cleanup: Cleanup::new(capacity)?,
    };
    k.work
        .admit_items(input.selected.len() as u64)
        .map_err(|_| E::Limit)?;
    result
        .bodies
        .try_reserve_exact(input.selected.len())
        .map_err(|_| E::Limit)?;
    for selection in input.selected {
        k.unit()?;
        result.bodies.push(DefinitionBodyV1::InternalHasherBorrow {
            reference: TargetTypeRefV1::Library {
                declaration: k.copy(selection.declaration)?,
                arguments: Vec::new(),
            },
            origin: selection.origin,
            representation_contract: k.copy(selection.representation_contract)?,
            argument_issuer: k.copy(selection.argument_issuer)?,
        });
    }
    k.sort(&mut result.bodies, reference)?;
    Ok(result)
}
pub(in crate::semantic) fn bodies(
    definitions: &[DefinitionV1],
    admitted: &Admitted,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut count = 0;
    for definition in definitions {
        k.unit()?;
        if matches!(
            &definition.body,
            DefinitionBodyV1::InternalHasherBorrow { .. }
        ) {
            count += 1;
            let expected = k
                .find(&admitted.bodies, reference(&definition.body), reference)?
                .ok_or(E::MissingReference)?;
            if !k.equal(&definition.body, expected)? {
                return Err(E::ProjectionMismatch);
            }
        }
    }
    if count != admitted.bodies.len() {
        return Err(E::MissingReference);
    }
    Ok(())
}

pub(in crate::semantic) fn imports(
    resource: &TargetTypeResourceV1,
    input: &InternalHasherSupportInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for selection in input.selected {
        k.unit()?;
        let mut selected = None;
        for approval in input.admission.approved {
            if k.equal(&approval.declaration.symbol, selection.declaration)? {
                selected = Some(approval.argument_issuer);
            }
        }
        let binding = selected.ok_or(E::HelperMismatch)?;
        let import = k
            .find(&resource.helper_imports, selection.argument_issuer, |i| {
                &i.key
            })?
            .ok_or(E::HelperMismatch)?;
        if !k.equal(&binding.declaration, &import.declaration)?
            || !k.equal(&binding.target.module, &import.module)?
            || !k.equal(&binding.target.name, &import.name)?
            || !k.equal(&binding.target.package.public_entry, &import.public_entry)?
            || binding.convention != import.convention
        {
            return Err(E::HelperMismatch);
        }
        match (&binding.abi, &import.abi) {
            (BoundaryAbi::LanguageModule { .. }, None) => {}
            (BoundaryAbi::Native { contract }, Some(actual)) if k.equal(contract, actual)? => {}
            _ => return Err(E::HelperMismatch),
        }
    }
    Ok(())
}
