use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::{
    BindingParameterV1, BindingReturnV1, TargetBindingReadErrorV1 as E,
};
use crate::semantic::target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*};

pub(in crate::semantic::target_binding_plan) fn prepared_value(
    value: GeneratedBodyValueV1<'_>,
    semantic: &crate::semantic::target_binding_plan::semantic_inputs::SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let reference = match value {
        GeneratedBodyValueV1::BindingParameter(value) => match value {
            BindingParameterV1::Source { r#type, .. } => Some(r#type),
            BindingParameterV1::Activation { frame, result, .. } => {
                if k.find(semantic.view.layouts, frame, |f| &f.symbol)?
                    .is_none()
                {
                    return Err(R::MissingReference.into());
                }
                if let Some(inputs) = semantic.final_input {
                    if k.find(&inputs.resource.admitted_data().api.frames, frame, |f| {
                        &f.symbol
                    })?
                    .is_none()
                    {
                        return Err(R::MissingReference.into());
                    }
                }
                Some(result)
            }
            _ => None,
        },
        GeneratedBodyValueV1::BindingReturn(value) => match value {
            BindingReturnV1::Call { result, .. } | BindingReturnV1::HelperStep { result, .. } => {
                Some(result)
            }
            _ => None,
        },
        GeneratedBodyValueV1::TypeParameter(value) => Some(&value.r#type),
        GeneratedBodyValueV1::TypeReturn { r#type, .. } => Some(r#type),
    };
    if let Some(reference) = reference {
        if crate::semantic::target_resource::kernel::internal_hasher::non_value(
            reference,
            semantic.view.definitions,
            k,
        )?
        .is_some()
        {
            return match value {
                GeneratedBodyValueV1::TypeParameter(parameter)
                    if parameter.ownership == crate::semantic::graph::Ownership::Borrow =>
                {
                    Ok(())
                }
                _ => Err(R::GraphInvalid.into()),
            };
        }
        crate::semantic::target_binding_plan::projection::resolve_reference(
            reference, semantic, k,
        )?;
    }
    Ok(())
}
