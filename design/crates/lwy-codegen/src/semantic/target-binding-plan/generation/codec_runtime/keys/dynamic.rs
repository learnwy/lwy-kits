//! Keep dynamic source identity and its explicit receiver in the concrete leaf ABI.
use super::*;
use crate::semantic::{
    target_binding_plan::{semantic_inputs::SemanticInputs, *},
    target_resource::TargetResourceReadErrorV1 as R,
};

pub(in crate::semantic::target_binding_plan) fn check(
    definition: &GeneratedBodyDefinitionV2<'_>,
    binding: &CodecImplementationBindingV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), R> {
    let GeneratedBodyEntryV1::Binding {
        leaf,
        key,
        role: BindingRoleKindV1::Call,
    } = definition.entry
    else {
        return Err(R::ProjectionMismatch);
    };
    let GeneratedBodySignatureV1::Binding(signature) = definition.signature else {
        return Err(R::ProjectionMismatch);
    };
    if signature.parameters.len() != binding.signature.parameters.len() {
        return Err(R::ProjectionMismatch);
    }
    for (actual, expected) in signature
        .parameters
        .iter()
        .zip(&binding.signature.parameters)
    {
        k.unit()?;
        let BindingParameterV1::Source { r#type, ownership } = actual else {
            return Err(R::ProjectionMismatch);
        };
        if *ownership != expected.ownership || !k.equal(r#type, &expected.r#type)? {
            return Err(R::ProjectionMismatch);
        }
    }
    let BindingReturnV1::Call { result, ownership } = &signature.returns else {
        return Err(R::ProjectionMismatch);
    };
    if *ownership != binding.signature.return_ownership
        || !k.equal(result, &binding.signature.returns)?
    {
        return Err(R::ProjectionMismatch);
    }
    source(leaf, key, binding, inputs, k)
}

pub(in crate::semantic::target_binding_plan) fn source(
    leaf: &str,
    key: &ConcreteBindingKeyV1,
    binding: &CodecImplementationBindingV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), R> {
    let CodecSourceOperationV1::Helper {
        key: helper,
        declaration,
    } = &binding.source
    else {
        return Err(R::HelperMismatch);
    };
    let OperationIdentityV1::Declaration(source) = &key.operation else {
        return Err(R::ProjectionMismatch);
    };
    let mut matched = 0u32;
    for builtin in inputs.builtins {
        k.unit()?;
        let BuiltinSourceRef::Symbol(actual) = builtin.source else {
            continue;
        };
        if !k
            .compare_bytes(leaf.as_bytes(), builtin.leaf.as_bytes())?
            .is_eq()
            || !k.equal(source, actual)?
        {
            continue;
        }
        let Some(signature) = builtin.signature else {
            return Err(R::MissingReference);
        };
        if !k.equal(signature, declaration)? {
            return Err(R::ProjectionMismatch);
        }
        for required in builtin.requirements {
            k.unit()?;
            if k.equal(&required.contract_id, &helper.contract_id)?
                && k.equal(&required.revision, &helper.revision)?
                && k.contains(&required.symbols, &helper.symbol)?
            {
                matched = matched.checked_add(1).ok_or(R::Limit)?;
            }
        }
    }
    if matched != 1 {
        return Err(R::MissingReference);
    }
    Ok(())
}
