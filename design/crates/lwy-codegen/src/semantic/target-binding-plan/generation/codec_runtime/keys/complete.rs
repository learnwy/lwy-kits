use super::*;
use crate::semantic::target_binding_plan::generated_body::checks::compare;
use crate::semantic::target_binding_plan::{GeneratedBodyEntryV1, GeneratedBodySignatureV1};
use crate::semantic::target_binding_plan::{
    TargetBindingInputsV1, TargetBindingPlanV1, TargetBindingReadErrorV1 as E,
};
use crate::semantic::{target_resource::*, target_types::*};
use TargetResourceReadErrorV1 as R;

pub(in crate::semantic::target_binding_plan) fn complete(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    definitions: &[GeneratedBodyDefinitionV2<'_>],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let resource = inputs.resource.admitted_data();
    let mut count = resource.api.operations.len();
    for instance in &plan.instances {
        k.unit()?;
        count = count.checked_add(instance.roles.len()).ok_or(R::Limit)?;
    }
    if definitions.len() != count {
        return Err(R::SymbolMismatch.into());
    }
    for (index, definition) in definitions.iter().enumerate() {
        k.unit()?;
        for prior in &definitions[..index] {
            if compare::entry(definition.entry, prior.entry, k)? {
                return Err(R::DuplicateKey.into());
            }
        }
        match definition.entry {
            GeneratedBodyEntryV1::Binding { leaf, key, role } => {
                let mut found = None;
                for instance in &plan.instances {
                    k.unit()?;
                    if crate::semantic::target_binding_plan::syntax::same(leaf, &instance.leaf, k)?
                        && k.equal(key, &instance.key)?
                    {
                        found = Some(instance);
                    }
                }
                let instance = found.ok_or(R::MissingReference)?;
                let actual = k
                    .find(&instance.roles, &role, |r| &r.role)?
                    .ok_or(R::MissingReference)?;
                if !compare::signature(
                    definition.signature,
                    GeneratedBodySignatureV1::Binding(&actual.signature),
                    k,
                )? || convention(definition.wrapper) != instance.convention
                    || !compare::control(definition.control, instance.control.as_ref(), k)?
                    || !k.contains(&instance.origins, &definition.origin)?
                {
                    return Err(R::SymbolMismatch.into());
                }
            }
            GeneratedBodyEntryV1::TypeOperation { .. }
            | GeneratedBodyEntryV1::CodecOperation { .. } => {
                let mut found = None;
                for link in &resource.operation_links {
                    k.unit()?;
                    let operation = resource
                        .api
                        .operations
                        .get(link.operation as usize)
                        .ok_or(R::MissingReference)?;
                    let same = match definition.entry {
                        GeneratedBodyEntryV1::TypeOperation { .. }
                            if !operation.role.is_codec() || resource.minor < 2 =>
                        {
                            compare::entry(
                                definition.entry,
                                GeneratedBodyEntryV1::TypeOperation {
                                    type_id: operation.type_id,
                                    role: operation.role,
                                    member: operation.member.as_deref(),
                                },
                                k,
                            )?
                        }
                        GeneratedBodyEntryV1::CodecOperation {
                            type_id,
                            role,
                            identity,
                        } if role.is_codec() => match &link.codec_identity {
                            Some(actual) => {
                                type_id == operation.type_id
                                    && role == operation.role
                                    && k.equal(identity, actual)?
                            }
                            None => false,
                        },
                        _ => false,
                    };
                    if same {
                        if found.is_some() {
                            return Err(R::DuplicateKey.into());
                        }
                        found = Some(operation);
                    }
                }
                let operation = found.ok_or(R::MissingReference)?;
                if !compare::signature(
                    definition.signature,
                    GeneratedBodySignatureV1::TypeOperation(&operation.signature),
                    k,
                )? || convention(definition.wrapper) != operation.signature.convention
                {
                    return Err(R::SymbolMismatch.into());
                }
                let origin = k
                    .find(&resource.symbol_bindings, &operation.target, |s| &s.target)?
                    .ok_or(R::SymbolMismatch)?
                    .origin;
                if origin != definition.origin {
                    return Err(R::SymbolMismatch.into());
                }
                match (operation.signature.convention, definition.control) {
                    (TargetConventionV1::Leaf, None) => {}
                    (
                        TargetConventionV1::CallbackFrame | TargetConventionV1::RuntimeIntrinsic,
                        Some(control),
                    ) => {
                        let semantic =
                            crate::semantic::target_binding_plan::semantic_inputs::SemanticInputs::from_final(inputs);
                        crate::semantic::target_binding_plan::controls::channels_for_convention(
                            control,
                            operation.signature.convention,
                            &semantic,
                            k,
                        )?;
                    }
                    _ => return Err(R::SymbolMismatch.into()),
                }
            }
        }
    }
    Ok(())
}

fn convention(adapter: GeneratedBodyAdapterInputV2<'_>) -> TargetConventionV1 {
    match adapter {
        GeneratedBodyAdapterInputV2::DirectV1(direct) => direct.binding.convention,
        GeneratedBodyAdapterInputV2::CodecV1(codec) => codec.signature.convention,
    }
}
