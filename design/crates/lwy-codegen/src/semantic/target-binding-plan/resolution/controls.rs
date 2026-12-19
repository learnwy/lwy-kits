//! Convention precedence and exact operation-indexed adapter roles/channels.
use super::super::semantic_inputs::SemanticInputs;
use super::super::*;
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
use TargetBindingReadErrorV1 as E;
fn runtime_signature(s: &DeclSignature, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    let mut runtime = s.call_mode != DeclCallMode::Sync
        || !s.effects.is_empty()
        || s.return_ownership == ReturnOwnership::Owned;
    for p in &s.parameters {
        k.unit()?;
        runtime |= p.ownership != Ownership::Value;
    }
    Ok(runtime)
}
pub(in crate::semantic::target_binding_plan) fn convention(
    instance: &BindingInstanceV1,
    input: &BindingOperationInputV1<'_>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetConventionV1, E> {
    let mut runtime =
        input.runtime_required || runtime_signature(&instance.normalized_signature, k)?;
    let mut callable = input.accepts_callable;
    for p in &instance.normalized_signature.parameters {
        callable |= super::super::projection::contains_callable(&p.ty, inputs, k)?;
    }
    if let Some(control) = input.control {
        for channel in &control.channels {
            k.unit()?;
            match &channel.payload {
                BindingChannelPayloadV1::SourceCallback { signature, .. } => {
                    callable = true;
                    runtime |= runtime_signature(signature, k)?;
                }
                BindingChannelPayloadV1::NativeEvent { .. } => runtime = true,
            }
        }
    }
    Ok(if runtime {
        TargetConventionV1::RuntimeIntrinsic
    } else if callable {
        TargetConventionV1::CallbackFrame
    } else {
        TargetConventionV1::Leaf
    })
}
fn source_parameters(
    actual: &[BindingParameterV1],
    expected: &[TargetParameterV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if actual.len() != expected.len() {
        return Err(E::ControlMismatch);
    }
    for (a, b) in actual.iter().zip(expected) {
        k.unit()?;
        let BindingParameterV1::Source { r#type, ownership } = a else {
            return Err(E::ControlMismatch);
        };
        if *ownership != b.ownership || !k.equal(r#type, &b.r#type)? {
            return Err(E::ControlMismatch);
        }
    }
    Ok(())
}
fn result(
    actual: &BindingReturnV1,
    input: &BindingOperationInputV1<'_>,
    kind: TargetConventionV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match (kind, actual) {
        (TargetConventionV1::Leaf, BindingReturnV1::Call { result, ownership })
        | (TargetConventionV1::CallbackFrame, BindingReturnV1::HelperStep { result, ownership }) => {
            if *ownership != input.signature.return_ownership || !k.equal(result, input.result)? {
                return Err(E::ControlMismatch);
            }
        }
        (TargetConventionV1::RuntimeIntrinsic, BindingReturnV1::FrameAction) => {}
        _ => return Err(E::ControlMismatch),
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn same_control(
    actual: &BindingControlPlanV1,
    expected: &BindingControlPlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if !k.equal(&actual.frame, &expected.frame)?
        || !k.equal(&actual.channels, &expected.channels)?
        || actual.types.len() != expected.types.len()
    {
        return Ok(false);
    }
    k.order(&actual.types, |t| &t.role)?;
    k.order(&expected.types, |t| &t.role)?;
    for ty in &actual.types {
        let Some(other) = k.find(&expected.types, &ty.role, |t| &t.role)? else {
            return Ok(false);
        };
        if !k.equal(ty, other)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(in crate::semantic::target_binding_plan) fn validate(
    instance: &BindingInstanceV1,
    input: &BindingOperationInputV1<'_>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if instance.convention != convention(instance, input, inputs, k)?
        || instance.selection.convention != instance.convention
    {
        return Err(E::ConventionMismatch);
    }
    if instance.roles.len() != super::super::symbols::roles(instance.convention).len() {
        return Err(E::ControlMismatch);
    }
    let control = match (&instance.control, input.control, instance.convention) {
        (None, None, TargetConventionV1::Leaf) => None,
        (
            Some(actual),
            Some(expected),
            TargetConventionV1::CallbackFrame | TargetConventionV1::RuntimeIntrinsic,
        ) if same_control(actual, expected, k)? => Some(actual),
        _ => return Err(E::ControlMismatch),
    };
    if input.parameters.len() != input.signature.parameters.len() {
        return Err(E::SignatureMismatch);
    }
    for (p, source) in input.parameters.iter().zip(&input.signature.parameters) {
        k.unit()?;
        if p.ownership != source.ownership {
            return Err(E::SignatureMismatch);
        }
        super::super::projection::matches(&source.ty, &p.r#type, inputs, k)?;
    }
    super::super::projection::matches(&input.signature.returns, input.result, inputs, k)?;
    for (actual, expected) in instance
        .roles
        .iter()
        .zip(super::super::symbols::roles(instance.convention))
    {
        k.unit()?;
        if actual.role != *expected || !k.equal(&actual.abi, &instance.selection.abi)? {
            return Err(E::ControlMismatch);
        }
        let s = &actual.signature;
        match actual.role {
            BindingRoleKindV1::Call | BindingRoleKindV1::Begin => {
                let count = input.parameters.len();
                let runtime = instance.convention == TargetConventionV1::RuntimeIntrinsic;
                if s.parameters.len() != count + usize::from(runtime) {
                    return Err(E::ControlMismatch);
                }
                source_parameters(&s.parameters[..count], input.parameters, k)?;
                if runtime {
                    let BindingParameterV1::Activation {
                        frame,
                        result,
                        return_ownership,
                    } = &s.parameters[count]
                    else {
                        return Err(E::ControlMismatch);
                    };
                    if !k.equal(frame, &control.ok_or(E::ControlMismatch)?.frame)?
                        || !k.equal(result, input.result)?
                        || *return_ownership != input.signature.return_ownership
                    {
                        return Err(E::ControlMismatch);
                    }
                }
                result(&s.returns, input, instance.convention, k)?;
            }
            BindingRoleKindV1::Resume => {
                let expected = if instance.convention == TargetConventionV1::CallbackFrame {
                    BindingParameterV1::CallbackReturn
                } else {
                    BindingParameterV1::ResumeEvent
                };
                if s.parameters.len() != 2
                    || !matches!(s.parameters[0], BindingParameterV1::HelperFrame)
                    || !k.equal(&s.parameters[1], &expected)?
                {
                    return Err(E::ControlMismatch);
                }
                result(&s.returns, input, instance.convention, k)?;
            }
            BindingRoleKindV1::Cancel => {
                if s.parameters.len() != 1
                    || !matches!(s.parameters[0], BindingParameterV1::HelperFrame)
                    || !matches!(s.returns, BindingReturnV1::CleanupStep)
                {
                    return Err(E::ControlMismatch);
                }
            }
            BindingRoleKindV1::Ack => {
                if s.parameters.len() != 2
                    || !matches!(s.parameters[0], BindingParameterV1::HelperFrame)
                    || !matches!(s.parameters[1], BindingParameterV1::CancellationAck)
                    || !matches!(s.returns, BindingReturnV1::CleanupStep)
                {
                    return Err(E::ControlMismatch);
                }
            }
        }
    }
    if !k.equal(&instance.selection.target, &instance.roles[0].target)? {
        return Err(E::ControlMismatch);
    }
    if let Some(control) = control {
        channels(control, instance, inputs, k)?;
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn channels(
    control: &BindingControlPlanV1,
    instance: &BindingInstanceV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    channels_for_convention(control, instance.convention, inputs, k)
}
pub(in crate::semantic::target_binding_plan) fn channels_for_convention(
    control: &BindingControlPlanV1,
    convention: TargetConventionV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let resource = &inputs.view;
    if k.find(resource.layouts, &control.frame, |f| &f.symbol)?
        .is_none()
    {
        return Err(R::MissingReference.into());
    }
    if let Some(final_input) = inputs.final_input {
        if k.find(
            &final_input.resource.admitted_data().api.frames,
            &control.frame,
            |f| &f.symbol,
        )?
        .is_none()
        {
            return Err(R::MissingReference.into());
        }
    }
    let mut callbacks = false;
    for (index, channel) in control.channels.iter().enumerate() {
        k.unit()?;
        if channel.index as usize != index || resource.origins.find(channel.origin, k)?.is_none() {
            return Err(E::ControlMismatch);
        }
        match &channel.payload {
            BindingChannelPayloadV1::SourceCallback {
                signature,
                parameters,
                result,
                return_ownership,
                callable_type,
            } => {
                callbacks = true;
                super::super::key::normalized_signature(signature, k)?;
                if parameters.len() != signature.parameters.len()
                    || *return_ownership != signature.return_ownership
                {
                    return Err(E::ControlMismatch);
                }
                for (p, s) in parameters.iter().zip(&signature.parameters) {
                    k.unit()?;
                    if p.ownership != s.ownership {
                        return Err(E::ControlMismatch);
                    }
                    super::super::projection::matches(&s.ty, &p.r#type, inputs, k)?;
                }
                super::super::projection::matches(&signature.returns, result, inputs, k)?;
                // Borrowed signature comparison avoids cloning recursive callback types.
                super::super::projection::callable(signature, callable_type, inputs, k)?;
                if convention == TargetConventionV1::CallbackFrame
                    && runtime_signature(signature, k)?
                {
                    return Err(E::ConventionMismatch);
                }
            }
            BindingChannelPayloadV1::NativeEvent {
                contract,
                protocol_symbol,
                completion_member,
                disposal_member,
            } => {
                let mut found = None;
                for native in inputs.native_events {
                    k.unit()?;
                    if k.equal(native.event, &channel.payload)? {
                        if found.is_some() {
                            return Err(R::DuplicateKey.into());
                        }
                        found = Some(native);
                    }
                }
                let native = found.ok_or(R::MissingReference)?;
                if contract.component.is_empty()
                    || protocol_symbol.is_empty()
                    || completion_member.is_empty()
                    || disposal_member.is_empty()
                    || !k.contains(native.members, completion_member)?
                    || !k.contains(native.members, disposal_member)?
                {
                    return Err(E::ControlMismatch);
                }
                if !k.equal(&contract.content, &native.resource.content)? {
                    return Err(E::ControlMismatch);
                }
                inputs.artifact(native.resource, k)?;
            }
        }
    }
    use ControlTypeRoleV1::*;
    let callback = convention == TargetConventionV1::CallbackFrame;
    let expected: &[ControlTypeRoleV1] = if callback {
        &[
            HelperFrame,
            CallbackRequest,
            CallbackReturn,
            CancellationAck,
        ]
    } else if callbacks {
        &[
            HelperFrame,
            CallbackRequest,
            CallbackReturn,
            ResumeEvent,
            CancellationAck,
            Activation,
            CompletionSlot,
        ]
    } else {
        &[
            HelperFrame,
            ResumeEvent,
            CancellationAck,
            Activation,
            CompletionSlot,
        ]
    };
    if control.types.len() != expected.len() {
        return Err(E::ControlMismatch);
    }
    for (ty, role) in control.types.iter().zip(expected) {
        k.unit()?;
        if ty.role != *role {
            return Err(E::ControlMismatch);
        }
    }
    Ok(())
}
