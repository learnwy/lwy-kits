use super::compare;
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::{TargetBindingInputsV1, TargetBindingReadErrorV1 as E};
use crate::semantic::target_resource::wire::closed_wire::*;
use crate::semantic::{target_resource::*, target_types::*};
use TargetResourceReadErrorV1 as R;

pub(in crate::semantic::target_binding_plan) fn selected(
    value: &TargetHelperBindingV1,
    contracts: &[crate::semantic::request::HelperContract],
    inputs: &crate::semantic::target_binding_plan::semantic_inputs::SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    super::artifacts::revision(&value.contract, k)?;
    let (_, contract) = crate::semantic::target_binding_plan::closure::requirement(
        &value.requirement,
        contracts,
        k,
    )?;
    let symbol = k
        .find(&contract.symbols, &value.symbol_id, |s| &s.id)?
        .ok_or(R::HelperMismatch)?;
    if !k.contains(&value.requirement.symbols, &value.symbol_id)?
        || !k.equal(&symbol.signature, &value.declaration)?
        || !crate::semantic::target_binding_plan::syntax::same(
            &contract.public_entry,
            &value.target.package.public_entry,
            k,
        )?
        || (!k.equal(&value.target.package, &inputs.package.package)?
            && !k.contains(&inputs.package.dependencies, &value.target.package)?)
    {
        return Err(R::HelperMismatch.into());
    }
    match (&value.abi, &symbol.abi) {
        (BoundaryAbi::Native { contract }, Some(actual)) if k.equal(contract, actual)? => {}
        (BoundaryAbi::LanguageModule { contract }, None)
            if k.equal(contract, &value.contract)? => {}
        _ => return Err(R::HelperMismatch.into()),
    }
    k.ident(&value.target.name)?;
    for token in &value.target.module {
        k.ident(token)?;
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn prepared(
    value: GeneratedBodyAdapterInputV1<'_>,
    approved: &[GeneratedBodyAdapterInputV1<'_>],
    contracts: &[crate::semantic::request::HelperContract],
    representations: &[GeneratedBodyRepresentationInputV1<'_>],
    inputs: &crate::semantic::target_binding_plan::semantic_inputs::SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut found = 0;
    for actual in approved {
        k.unit()?;
        if compare::adapter(value, *actual, k)? {
            found += 1;
        }
    }
    if found != 1 {
        return Err(R::HelperMismatch.into());
    }
    selected(value.binding, contracts, inputs, k)?;
    use crate::semantic::target_binding_plan::BindingReturnV1 as Return;
    let compatible = match value.signature {
        GeneratedBodySignatureV1::TypeOperation(s) => value.binding.convention == s.convention,
        GeneratedBodySignatureV1::Binding(s) => match &s.returns {
            Return::Call { .. } => value.binding.convention == TargetConventionV1::Leaf,
            Return::HelperStep { .. } => {
                value.binding.convention == TargetConventionV1::CallbackFrame
            }
            Return::FrameAction => value.binding.convention == TargetConventionV1::RuntimeIntrinsic,
            Return::CleanupStep => value.binding.convention != TargetConventionV1::Leaf,
        },
    };
    if !compatible {
        return Err(R::HelperMismatch.into());
    }
    let count = match value.signature {
        GeneratedBodySignatureV1::Binding(s) => s.parameters.len(),
        GeneratedBodySignatureV1::TypeOperation(s) => s.parameters.len(),
    };
    if value.representations.len() != count.checked_add(1).ok_or(R::Limit)? {
        return Err(R::HelperMismatch.into());
    }
    for (index, representation) in value.representations.iter().enumerate() {
        k.unit()?;
        super::artifacts::revision(representation.revision, k)?;
        let expected = match value.signature {
            GeneratedBodySignatureV1::Binding(s) => match s.parameters.get(index) {
                Some(v) => GeneratedBodyValueV1::BindingParameter(v),
                None => GeneratedBodyValueV1::BindingReturn(&s.returns),
            },
            GeneratedBodySignatureV1::TypeOperation(s) => match s.parameters.get(index) {
                Some(v) => GeneratedBodyValueV1::TypeParameter(v),
                None => GeneratedBodyValueV1::TypeReturn {
                    r#type: &s.returns,
                    ownership: s.return_ownership,
                },
            },
        };
        if !compare::value(representation.value, expected, k)? {
            return Err(R::HelperMismatch.into());
        }
        if let GeneratedBodyValueV1::TypeParameter(parameter) = representation.value {
            if let Some(DefinitionBodyV1::InternalHasherBorrow {
                representation_contract,
                argument_issuer,
                ..
            }) = crate::semantic::target_resource::kernel::internal_hasher::non_value(
                &parameter.r#type,
                inputs.view.definitions,
                k,
            )? {
                let GeneratedBodySignatureV1::TypeOperation(signature) = value.signature else {
                    return Err(R::GraphInvalid.into());
                };
                if index != 1
                    || parameter.ownership != crate::semantic::graph::Ownership::Borrow
                    || signature.parameters.len() != 2
                    || signature.context != TargetContextV1::Call
                    || signature.convention != TargetConventionV1::Leaf
                    || !k.equal(representation.revision, representation_contract)?
                    || !k.equal(
                        &representation.binding.requirement.contract_id,
                        &argument_issuer.contract_id,
                    )?
                    || !k.equal(
                        &representation.binding.requirement.revision,
                        &argument_issuer.revision,
                    )?
                    || !k.equal(&representation.binding.symbol_id, &argument_issuer.symbol)?
                {
                    return Err(R::HelperMismatch.into());
                }
            }
        }
        super::references::prepared_value(representation.value, inputs, k)?;
        let mut found = 0;
        for approved in representations {
            k.unit()?;
            if compare::representation(*representation, *approved, k)? {
                found += 1;
            }
        }
        if found != 1 {
            return Err(R::HelperMismatch.into());
        }
        selected(representation.binding, contracts, inputs, k)?;
    }
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn validate(
    value: GeneratedBodyAdapterInputV1<'_>,
    approved: &[GeneratedBodyAdapterInputV1<'_>],
    admission: &GeneratedBodyAdmissionV1<'_>,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    prepared(
        value,
        approved,
        admission.contracts,
        admission.representations,
        &crate::semantic::target_binding_plan::semantic_inputs::SemanticInputs::from_final(inputs),
        k,
    )
}
