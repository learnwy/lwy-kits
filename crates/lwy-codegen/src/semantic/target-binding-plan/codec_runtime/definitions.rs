//! Join original Codec definitions to separately selected implementation records.
use super::*;
use crate::semantic::{
    target_binding_plan::{GeneratedBodyEntryV1, GeneratedBodySignatureV1},
    target_resource::{TargetResourceReadErrorV1 as R, closed_wire::*},
    target_types::ValueOperationRoleV1,
};

fn role(value: CodecRuntimeRoleV1) -> ValueOperationRoleV1 {
    use CodecRuntimeRoleV1 as C;
    use ValueOperationRoleV1 as V;
    match value {
        C::Value => V::CodecValue,
        C::Encode => V::CodecEncode,
        C::Decode => V::CodecDecode,
        C::ToJson => V::CodecToJson,
        C::FromJson => V::CodecFromJson,
        C::Schema => V::CodecSchema,
        C::Version => V::CodecIdentity,
    }
}

/// Join every selected or dynamic original definition before emission; membership is separate.
pub(in crate::semantic::target_binding_plan) fn codec_definitions(
    body: &GeneratedBodyPreInputsV2<'_>,
    inputs: &crate::semantic::target_binding_plan::semantic_inputs::SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), R> {
    for definition in body.definitions {
        k.unit()?;
        match definition.wrapper {
            GeneratedBodyAdapterInputV2::DirectV1(_) => {
                if matches!(
                    definition.entry,
                    GeneratedBodyEntryV1::CodecOperation { .. }
                ) {
                    return Err(R::HelperMismatch);
                }
            }
            GeneratedBodyAdapterInputV2::CodecV1(selected) => {
                if !k.contains(&body.codec_runtime.bindings, selected)? {
                    return Err(R::MissingReference);
                }
                let [GeneratedBodyAdapterInputV2::CodecV1(helper)] = definition.helpers else {
                    return Err(R::HelperMismatch);
                };
                if !k.equal(selected, *helper)? {
                    return Err(R::HelperMismatch);
                }
                for approved in [body.wrappers, body.helpers] {
                    let mut found = false;
                    for adapter in approved {
                        k.unit()?;
                        if let GeneratedBodyAdapterInputV2::CodecV1(actual) = adapter {
                            found |= k.equal(selected, *actual)?;
                        }
                    }
                    if !found {
                        return Err(R::MissingReference);
                    }
                }
            }
        }
    }
    for binding in &body.codec_runtime.bindings {
        k.unit()?;
        let mut count = 0u32;
        for definition in body.definitions {
            k.unit()?;
            let GeneratedBodyAdapterInputV2::CodecV1(selected) = definition.wrapper else {
                continue;
            };
            if !k.equal(selected, binding)? {
                continue;
            }
            count = count.checked_add(1).ok_or(R::Limit)?;
            match &binding.recipe {
                CodecImplementationRecipeV1::SelectedEntry {
                    role: selected_role,
                    identity,
                    ..
                } => {
                    let GeneratedBodyEntryV1::CodecOperation {
                        type_id,
                        role: actual_role,
                        identity: actual_identity,
                    } = definition.entry
                    else {
                        return Err(R::ProjectionMismatch);
                    };
                    if type_id != binding.value
                        || actual_role != role(*selected_role)
                        || !k.equal(actual_identity, identity)?
                    {
                        return Err(R::ProjectionMismatch);
                    }
                    let GeneratedBodySignatureV1::TypeOperation(signature) = definition.signature
                    else {
                        return Err(R::HelperMismatch);
                    };
                    if !k.equal(signature, &binding.signature)? {
                        return Err(R::ProjectionMismatch);
                    }
                }
                CodecImplementationRecipeV1::DynamicFamily { .. } => {
                    super::dynamic::check(definition, binding, inputs, k)?
                }
            }
        }
        // Selected entries are the seven executable Codec obligations. A dynamic
        // record may instead be a native dependency of a source body; it then has
        // no native factory definition. Any actual native definition above still
        // requires the unchanged complete signature and original-source join.
        let valid = match binding.recipe {
            CodecImplementationRecipeV1::SelectedEntry { .. } => count == 1,
            CodecImplementationRecipeV1::DynamicFamily { .. } => count <= 1,
        };
        if !valid {
            return Err(R::MissingReference);
        }
    }
    Ok(())
}
