//! Actual channel records are reconstructed from emitted control definitions.
use super::control_ir::*;
#[cfg(test)]
use crate::semantic::graph::{OriginId, Ownership, ReturnOwnership, TypeId};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    request::DeclSignature,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E, wire::closed_wire::*},
    target_types::*,
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};

/// Owns every recursive intermediate until the complete actual plan is adopted.
pub(in crate::semantic::render::typescript) struct ActualControl {
    plan: Option<BindingControlPlanV1>,
    channels: Vec<BindingChannelV1>,
    signature: Option<DeclSignature>,
    parameters: Vec<TargetParameterV1>,
    result: Option<TargetTypeRefV1>,
    callable: Option<TargetTypeRefV1>,
    cleanup: Cleanup,
}
impl Drop for ActualControl {
    fn drop(&mut self) {
        self.plan.take().discard(&mut self.cleanup);
        std::mem::take(&mut self.channels).discard(&mut self.cleanup);
        self.signature.take().discard(&mut self.cleanup);
        std::mem::take(&mut self.parameters).discard(&mut self.cleanup);
        self.result.take().discard(&mut self.cleanup);
        self.callable.take().discard(&mut self.cleanup);
    }
}
impl ActualControl {
    pub(in crate::semantic::render::typescript) fn declaration(&self) -> &BindingControlPlanV1 {
        self.plan
            .as_ref()
            .expect("completed control materialization")
    }
    fn callback(&mut self, case: &CallbackCase<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
        self.signature = Some(k.copy(case.signature)?);
        k.admit_items(case.parameters.len() as u64)
            .map_err(|_| E::Limit)?;
        self.parameters
            .try_reserve_exact(case.parameters.len())
            .map_err(|_| E::Limit)?;
        for parameter in case.parameters {
            k.unit()?;
            self.parameters.push(k.copy(parameter)?);
        }
        self.result = Some(k.copy(case.result)?);
        self.callable = Some(k.copy(case.callable)?);
        // All recursive children already have an iterative cleanup owner, and
        // the outer channel vector was reserved before any child was copied.
        self.channels.push(BindingChannelV1 {
            index: case.index,
            origin: case.origin,
            payload: BindingChannelPayloadV1::SourceCallback {
                signature: self.signature.take().ok_or(E::Encoding)?,
                parameters: std::mem::take(&mut self.parameters),
                result: self.result.take().ok_or(E::Encoding)?,
                return_ownership: case.ownership,
                callable_type: self.callable.take().ok_or(E::Encoding)?,
            },
        });
        Ok(())
    }
}
fn rejected(error: E) -> RenderRejected {
    RenderRejected {
        code: if error == E::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
fn callback_bytes(case: &CallbackCase<'_>, k: &mut Kernel<'_, '_>) -> Result<usize, E> {
    let mut bytes = k.key(case.signature)?.len();
    for parameter in case.parameters {
        k.unit()?;
        bytes = bytes.checked_add(k.key(parameter)?.len()).ok_or(E::Limit)?;
    }
    bytes = bytes
        .checked_add(k.key(case.result)?.len())
        .ok_or(E::Limit)?;
    bytes
        .checked_add(k.key(case.callable)?.len())
        .ok_or(E::Limit)
}
fn same_callback(
    a: &CallbackCase<'_>,
    b: &CallbackCase<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.index != b.index
        || a.origin != b.origin
        || a.ownership != b.ownership
        || a.parameters.len() != b.parameters.len()
        || !k.equal(a.signature, b.signature)?
        || !k.equal(a.result, b.result)?
        || !k.equal(a.callable, b.callable)?
    {
        return Ok(false);
    }
    for (a, b) in a.parameters.iter().zip(b.parameters) {
        k.unit()?;
        if !k.equal(a, b)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn copy_text(text: &str, k: &mut Kernel<'_, '_>) -> Result<String, E> {
    if text.len() as u64 > k.byte_limit() {
        return Err(E::Limit);
    }
    k.admit_items(text.len() as u64).map_err(|_| E::Limit)?;
    let mut output = String::new();
    output.try_reserve_exact(text.len()).map_err(|_| E::Limit)?;
    for scalar in text.chars() {
        for _ in 0..scalar.len_utf8() {
            k.unit()?;
        }
        output.push(scalar);
    }
    Ok(output)
}
/// Request/return/event definitions must agree on their actual callback payloads;
/// no expected candidate plan is accepted as the output-side record.
fn check_callbacks(
    family: &ControlFamily<'_>,
    basis: &[EventCase<'_>],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for declaration in &family.declarations {
        k.unit()?;
        let cases = match &declaration.body {
            ControlBody::CallbackRequest(cases) | ControlBody::CallbackReturn(cases) => cases,
            _ => continue,
        };
        let mut at = 0;
        for event in basis {
            k.unit()?;
            if let EventCase::Callback(expected) = event {
                let actual = cases.get(at).ok_or(E::ProjectionMismatch)?;
                if !same_callback(actual, expected, k)? {
                    return Err(E::ProjectionMismatch);
                }
                at += 1;
            }
        }
        if at != cases.len() {
            return Err(E::ProjectionMismatch);
        }
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn actual_control(
    family: &ControlFamily<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ActualControl, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let mut callbacks = None;
            let mut events = None;
            let mut activation = None;
            let mut completion = None;
            for declaration in &family.declarations {
                k.unit()?;
                match &declaration.body {
                    ControlBody::CallbackRequest(cases) => callbacks = Some(cases.as_slice()),
                    ControlBody::ResumeEvent(cases) => events = Some(cases.as_slice()),
                    ControlBody::Activation { result, ownership } => {
                        activation = Some((*result, *ownership))
                    }
                    ControlBody::CompletionSlot { result, ownership } => {
                        completion = Some((*result, *ownership))
                    }
                    _ => {}
                }
            }
            if let Some((result, ownership)) = activation {
                let (other, other_ownership) = completion.ok_or(E::ProjectionMismatch)?;
                if ownership != other_ownership || !k.equal(result, other)? {
                    return Err(E::ProjectionMismatch);
                }
            } else if completion.is_some() {
                return Err(E::ProjectionMismatch);
            }
            let count = events.map_or_else(|| callbacks.map_or(0, <[_]>::len), <[_]>::len);
            let mut bytes = 0usize;
            if let Some(events) = events {
                check_callbacks(family, events, k)?;
                for event in events {
                    k.unit()?;
                    if let EventCase::Callback(case) = event {
                        bytes = bytes
                            .checked_add(callback_bytes(case, k)?)
                            .ok_or(E::Limit)?;
                    }
                }
            } else if let Some(cases) = callbacks {
                for case in cases {
                    k.unit()?;
                    bytes = bytes
                        .checked_add(callback_bytes(case, k)?)
                        .ok_or(E::Limit)?;
                }
                for declaration in &family.declarations {
                    if let ControlBody::CallbackReturn(returns) = &declaration.body {
                        if returns.len() != cases.len() {
                            return Err(E::ProjectionMismatch);
                        }
                        for (a, b) in cases.iter().zip(returns) {
                            k.unit()?;
                            if !same_callback(a, b, k)? {
                                return Err(E::ProjectionMismatch);
                            }
                        }
                    }
                }
            }
            let capacity = bytes.checked_mul(2).ok_or(E::Limit)?;
            k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
            let cleanup = Cleanup::new(capacity)?;
            let mut output = ActualControl {
                plan: None,
                channels: Vec::new(),
                signature: None,
                parameters: Vec::new(),
                result: None,
                callable: None,
                cleanup,
            };
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            output
                .channels
                .try_reserve_exact(count)
                .map_err(|_| E::Limit)?;
            if let Some(events) = events {
                for event in events {
                    k.unit()?;
                    match event {
                        EventCase::Callback(case) => output.callback(case, k)?,
                        EventCase::Native {
                            index,
                            origin,
                            contract,
                            protocol,
                            completion,
                            disposal,
                        } => {
                            output.channels.push(BindingChannelV1 {
                                index: *index,
                                origin: *origin,
                                payload: BindingChannelPayloadV1::NativeEvent {
                                    contract: k.copy(*contract)?,
                                    protocol_symbol: copy_text(protocol, k)?,
                                    completion_member: copy_text(completion, k)?,
                                    disposal_member: copy_text(disposal, k)?,
                                },
                            });
                        }
                    }
                }
            } else if let Some(cases) = callbacks {
                for case in cases {
                    k.unit()?;
                    output.callback(case, k)?;
                }
            }
            for (index, channel) in output.channels.iter().enumerate() {
                k.unit()?;
                if index != channel.index as usize {
                    return Err(E::ProjectionMismatch);
                }
            }
            k.admit_items(family.declarations.len() as u64)
                .map_err(|_| E::Limit)?;
            let mut types = Vec::new();
            types
                .try_reserve_exact(family.declarations.len())
                .map_err(|_| E::Limit)?;
            for declaration in &family.declarations {
                k.unit()?;
                let role = match declaration.body {
                    ControlBody::HelperFrame => ControlTypeRoleV1::HelperFrame,
                    ControlBody::CallbackRequest(_) => ControlTypeRoleV1::CallbackRequest,
                    ControlBody::CallbackReturn(_) => ControlTypeRoleV1::CallbackReturn,
                    ControlBody::ResumeEvent(_) => ControlTypeRoleV1::ResumeEvent,
                    ControlBody::CancellationAck => ControlTypeRoleV1::CancellationAck,
                    ControlBody::Activation { .. } => ControlTypeRoleV1::Activation,
                    ControlBody::CompletionSlot { .. } => ControlTypeRoleV1::CompletionSlot,
                };
                types.push(ControlTypeSymbolV1 {
                    role,
                    target: k.copy(declaration.target)?,
                });
            }
            let frame = k.copy(family.frame)?;
            output.plan = Some(BindingControlPlanV1 {
                frame,
                channels: std::mem::take(&mut output.channels),
                types,
            });
            Ok(output)
        },
        rejected,
    )
}

#[cfg(test)]
mod tests;
