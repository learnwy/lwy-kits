//! Original source declarations and closed runtime recipes, checked before emission.
use super::*;
use crate::semantic::{
    graph::ReturnOwnership,
    request::{HelperContract, HelperRequirement, TypeEmissionRequest},
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::{TargetContextV1, TargetConventionV1, TargetTypeRefV1},
};

fn source_name(role: CodecRuntimeRoleV1) -> Option<&'static str> {
    use CodecRuntimeRoleV1::*;
    match role {
        Value => None,
        Encode => Some("C/encode"),
        Decode => Some("C/decode"),
        ToJson => Some("C/to_json"),
        FromJson => Some("C/from_json"),
        Schema => Some("C/schema"),
        Version => Some("C/version"),
    }
}

fn selected_owners(role: CodecRuntimeRoleV1) -> &'static [CodecRepresentationOwnerV1] {
    use CodecRepresentationOwnerV1 as O;
    use CodecRuntimeRoleV1 as R;
    match role {
        R::Value => &[O::Codec],
        R::Encode => &[
            O::Value,
            O::EncodeLimits,
            O::HostResult,
            O::Bytes,
            O::EncodeError,
        ],
        R::Decode => &[
            O::Bytes,
            O::DecodeLimits,
            O::HostResult,
            O::Value,
            O::DecodeError,
        ],
        R::ToJson => &[O::Value, O::HostResult, O::Json, O::EncodeError],
        R::FromJson => &[O::Json, O::HostResult, O::Value, O::DecodeError],
        R::Schema => &[O::Schema],
        R::Version => &[O::Identity],
    }
}

/// Check source declarations and recipe identity only; this is not full V2 admission.
pub(in crate::semantic) fn source_associations(
    abi: &CodecRuntimeAbiV1,
    request: &TypeEmissionRequest,
    requirements: &[HelperRequirement],
    contracts: &[HelperContract],
    k: &mut Kernel<'_, '_>,
) -> Result<(), R> {
    k.order(&abi.representations, |representation| representation)?;
    for (index, binding) in abi.bindings.iter().enumerate() {
        k.unit()?;
        let (role, selected) = match &binding.recipe {
            CodecImplementationRecipeV1::SelectedEntry {
                role,
                request_index,
                identity,
            } => {
                let selected = request
                    .codecs
                    .get(*request_index as usize)
                    .ok_or(R::MissingReference)?;
                if selected.root != binding.value
                    || selected.identity.profile != binding.profile
                    || !k.equal(identity, &selected.identity)?
                {
                    return Err(R::ProjectionMismatch);
                }
                (*role, true)
            }
            CodecImplementationRecipeV1::DynamicFamily { role } => {
                let mut found = false;
                for selected in &request.codecs {
                    k.unit()?;
                    found |= selected.root == binding.value
                        && selected.identity.profile == binding.profile;
                }
                if !found {
                    return Err(R::MissingReference);
                }
                (*role, false)
            }
        };
        if !selected && role == CodecRuntimeRoleV1::Value {
            return Err(R::HelperMismatch);
        }
        match (&binding.source, source_name(role)) {
            (
                CodecSourceOperationV1::Value {
                    request_index,
                    value,
                    identity,
                },
                None,
            ) if selected => {
                let selected = request
                    .codecs
                    .get(*request_index as usize)
                    .ok_or(R::MissingReference)?;
                if selected.root != *value
                    || *value != binding.value
                    || !k.equal(identity, &selected.identity)?
                {
                    return Err(R::ProjectionMismatch);
                }
                let CodecImplementationRecipeV1::SelectedEntry {
                    request_index: expected,
                    identity: expected_identity,
                    ..
                } = &binding.recipe
                else {
                    return Err(R::HelperMismatch);
                };
                if request_index != expected || !k.equal(identity, expected_identity)? {
                    return Err(R::ProjectionMismatch);
                }
            }
            (CodecSourceOperationV1::Helper { key, declaration }, Some(expected)) => {
                if !k
                    .compare_bytes(key.contract_id.as_bytes(), b"H-WIRE")?
                    .is_eq()
                    || !k
                        .compare_bytes(key.symbol.as_bytes(), expected.as_bytes())?
                        .is_eq()
                {
                    return Err(R::HelperMismatch);
                }
                let requirement = k
                    .find(requirements, &key.contract_id, |item| &item.contract_id)?
                    .ok_or(R::MissingReference)?;
                if !k.equal(&requirement.revision, &key.revision)?
                    || !k.contains(&requirement.symbols, &key.symbol)?
                {
                    return Err(R::HelperMismatch);
                }
                let contract = k
                    .find(contracts, &key.contract_id, |item| &item.id)?
                    .ok_or(R::MissingReference)?;
                let frozen = k
                    .find(&request.helper_contracts, &key.contract_id, |item| &item.id)?
                    .ok_or(R::MissingReference)?;
                let symbol = k
                    .find(&contract.symbols, &key.symbol, |item| &item.id)?
                    .ok_or(R::MissingReference)?;
                if !k.equal(contract, frozen)?
                    || !k.equal(&contract.revision, &key.revision)?
                    || !k.equal(&symbol.signature, declaration)?
                {
                    return Err(R::HelperMismatch);
                }
            }
            _ => return Err(R::HelperMismatch),
        }
        let expected: &[CodecRuntimeSignatureV1] = if selected {
            &[
                CodecRuntimeSignatureV1::CompiledEntry,
                CodecRuntimeSignatureV1::SelectedBoundary,
                CodecRuntimeSignatureV1::ScopeLeaf,
            ]
        } else {
            &[
                CodecRuntimeSignatureV1::DynamicBoundary,
                CodecRuntimeSignatureV1::ScopeLeaf,
            ]
        };
        let has_result_arms = matches!(
            role,
            CodecRuntimeRoleV1::Encode
                | CodecRuntimeRoleV1::Decode
                | CodecRuntimeRoleV1::ToJson
                | CodecRuntimeRoleV1::FromJson
        );
        let representation_count = binding
            .signature
            .parameters
            .len()
            .checked_add(if has_result_arms { 3 } else { 1 })
            .ok_or(R::Limit)?;
        if binding.exports.len() != expected.len()
            || binding.signature.context != TargetContextV1::Call
            || binding.signature.convention != TargetConventionV1::Leaf
            || binding.representations.len() != representation_count
        {
            return Err(R::HelperMismatch);
        }
        for (actual, required) in binding.exports.iter().zip(expected) {
            k.unit()?;
            if actual != required {
                return Err(R::HelperMismatch);
            }
        }
        for (position, representation) in binding.representations.iter().enumerate() {
            k.unit()?;
            let expected_owner = if !selected && position == 0 {
                Some(CodecRepresentationOwnerV1::Codec)
            } else {
                selected_owners(role)
                    .get(position - usize::from(!selected))
                    .copied()
            };
            if expected_owner != Some(representation.owner) {
                return Err(R::ProjectionMismatch);
            }
            if !k.contains(&abi.representations, representation)?
                || !k.equal(&representation.revision, &abi.revision)?
            {
                return Err(R::MissingReference);
            }
            let expected = match binding.signature.parameters.get(position) {
                Some(parameter) => match &representation.position {
                    CodecRepresentationPositionV1::Argument {
                        index,
                        source,
                        ownership,
                    } => {
                        *index as usize == position
                            && *ownership == parameter.ownership
                            && k.equal(source, &parameter.r#type)?
                    }
                    _ => false,
                },
                None if position == binding.signature.parameters.len() => {
                    match &representation.position {
                        CodecRepresentationPositionV1::Return { source, ownership } => {
                            *ownership == binding.signature.return_ownership
                                && k.equal(source, &binding.signature.returns)?
                        }
                        _ => false,
                    }
                }
                None if has_result_arms => {
                    let index = position - binding.signature.parameters.len() - 1;
                    let arm = if index == 0 {
                        CodecResultArmV1::Success
                    } else {
                        CodecResultArmV1::Failure
                    };
                    match (&binding.signature.returns, &representation.position) {
                        (
                            TargetTypeRefV1::Library { arguments, .. },
                            CodecRepresentationPositionV1::ResultArm {
                                arm: actual,
                                source,
                                ownership,
                            },
                        ) if arguments.len() == 2 && index < 2 => {
                            *actual == arm
                                && *ownership == ReturnOwnership::Value
                                && k.equal(source, &arguments[index])?
                        }
                        _ => false,
                    }
                }
                None => false,
            };
            let (capability, conversion, constructors): (_, _, &[CodecRuntimeSignatureV1]) =
                match representation.owner {
                    CodecRepresentationOwnerV1::Value
                    | CodecRepresentationOwnerV1::Bytes
                    | CodecRepresentationOwnerV1::Json => (
                        CodecRepresentationCapabilityV1::Value,
                        CodecConversionV1::RegisteredValue,
                        &[],
                    ),
                    CodecRepresentationOwnerV1::Codec => (
                        CodecRepresentationCapabilityV1::Value,
                        CodecConversionV1::RegisteredValue,
                        &[
                            CodecRuntimeSignatureV1::Declaration,
                            CodecRuntimeSignatureV1::Family,
                        ],
                    ),
                    CodecRepresentationOwnerV1::EncodeLimits => (
                        CodecRepresentationCapabilityV1::Owned,
                        CodecConversionV1::EncodeLimits,
                        &[CodecRuntimeSignatureV1::Support],
                    ),
                    CodecRepresentationOwnerV1::DecodeLimits => (
                        CodecRepresentationCapabilityV1::Owned,
                        CodecConversionV1::DecodeLimits,
                        &[CodecRuntimeSignatureV1::Support],
                    ),
                    CodecRepresentationOwnerV1::EncodeError => (
                        CodecRepresentationCapabilityV1::Result,
                        CodecConversionV1::EncodeError,
                        &[CodecRuntimeSignatureV1::Support],
                    ),
                    CodecRepresentationOwnerV1::DecodeError => (
                        CodecRepresentationCapabilityV1::Result,
                        CodecConversionV1::DecodeError,
                        &[CodecRuntimeSignatureV1::Support],
                    ),
                    CodecRepresentationOwnerV1::Schema => (
                        CodecRepresentationCapabilityV1::Result,
                        CodecConversionV1::Schema,
                        &[CodecRuntimeSignatureV1::Support],
                    ),
                    CodecRepresentationOwnerV1::Identity => (
                        CodecRepresentationCapabilityV1::Result,
                        CodecConversionV1::Identity,
                        &[CodecRuntimeSignatureV1::Support],
                    ),
                    CodecRepresentationOwnerV1::HostResult => (
                        CodecRepresentationCapabilityV1::Result,
                        CodecConversionV1::HostResult,
                        &[CodecRuntimeSignatureV1::HostResult],
                    ),
                };
            if !expected
                || representation.capability != capability
                || representation.conversion != conversion
                || representation.constructors.len() != constructors.len()
            {
                return Err(R::ProjectionMismatch);
            }
            for (actual, required) in representation.constructors.iter().zip(constructors) {
                k.unit()?;
                if actual != required {
                    return Err(R::ProjectionMismatch);
                }
            }
        }
        for previous in &abi.bindings[..index] {
            k.unit()?;
            if k.equal(&previous.recipe, &binding.recipe)?
                && previous.value == binding.value
                && previous.profile == binding.profile
            {
                return Err(R::DuplicateKey);
            }
        }
    }
    for (index, codec) in request.codecs.iter().enumerate() {
        let index = u32::try_from(index).map_err(|_| R::Limit)?;
        for role in [
            CodecRuntimeRoleV1::Value,
            CodecRuntimeRoleV1::Encode,
            CodecRuntimeRoleV1::Decode,
            CodecRuntimeRoleV1::ToJson,
            CodecRuntimeRoleV1::FromJson,
            CodecRuntimeRoleV1::Schema,
            CodecRuntimeRoleV1::Version,
        ] {
            let mut count = 0u32;
            for binding in &abi.bindings {
                k.unit()?;
                if let CodecImplementationRecipeV1::SelectedEntry {
                    role: actual,
                    request_index,
                    identity,
                } = &binding.recipe
                {
                    if *actual == role
                        && *request_index == index
                        && binding.value == codec.root
                        && k.equal(identity, &codec.identity)?
                    {
                        count = count.checked_add(1).ok_or(R::Limit)?;
                    }
                }
            }
            if count != 1 {
                return Err(R::MissingReference);
            }
        }
    }
    Ok(())
}
