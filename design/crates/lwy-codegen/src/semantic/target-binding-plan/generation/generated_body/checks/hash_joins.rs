//! Positional and required-definition joins to already admitted non-value support.
use super::compare;
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::{
    TargetBindingReadErrorV1 as E, semantic_inputs::SemanticInputs,
};
use crate::semantic::{
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
pub(in crate::semantic::target_binding_plan) fn representation(
    representation: GeneratedBodyRepresentationInputV1<'_>,
    body: &GeneratedBodyPreInputsV1<'_>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if let GeneratedBodyValueV1::TypeParameter(parameter) = representation.value {
        if let Some(crate::semantic::target_resource::DefinitionBodyV1::InternalHasherBorrow {
            representation_contract,
            argument_issuer,
            ..
        }) = crate::semantic::target_resource::kernel::internal_hasher::non_value(
            &parameter.r#type,
            inputs.view.definitions,
            k,
        )? {
            if !k.equal(representation.revision, representation_contract)?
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
            let mut associated = false;
            for definition in body.definitions {
                k.unit()?;
                if let GeneratedBodyEntryV1::TypeOperation {
                    role: ValueOperationRoleV1::HashInternal,
                    member: None,
                    ..
                } = definition.entry
                {
                    if let GeneratedBodySignatureV1::TypeOperation(signature) = definition.signature
                    {
                        if let Some(expected) = signature.parameters.get(1) {
                            if compare::value(
                                representation.value,
                                GeneratedBodyValueV1::TypeParameter(expected),
                                k,
                            )? {
                                associated = true;
                            }
                        }
                    }
                }
            }
            if !associated {
                return Err(R::GraphInvalid.into());
            }
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn required(
    body: &GeneratedBodyPreInputsV1<'_>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for definition in inputs.view.definitions {
        k.unit()?;
        if let crate::semantic::target_resource::DefinitionBodyV1::InternalHasherBorrow {
            reference,
            ..
        } = &definition.body
        {
            let mut used = false;
            for required in body.definitions {
                k.unit()?;
                if let GeneratedBodyEntryV1::TypeOperation {
                    role: ValueOperationRoleV1::HashInternal,
                    member: None,
                    ..
                } = required.entry
                {
                    if let GeneratedBodySignatureV1::TypeOperation(signature) = required.signature {
                        if let Some(parameter) = signature.parameters.get(1) {
                            if k.equal(&parameter.r#type, reference)? {
                                used = true;
                            }
                        }
                    }
                }
            }
            if !used {
                return Err(R::GraphInvalid.into());
            }
        }
    }
    Ok(())
}
