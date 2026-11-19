//! Operation-indexed control definitions retain independent channel payload facts.
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::DeclSignature,
    target_binding_plan::*,
    target_resource::SourceTargetWorkV1,
    target_types::*,
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
/// Each callback case retains concrete projected source and callable types.
pub(in crate::semantic::render::typescript) struct CallbackCase<'a> {
    pub index: u32,
    pub origin: OriginId,
    pub signature: &'a DeclSignature,
    pub parameters: &'a [TargetParameterV1],
    pub result: &'a TargetTypeRefV1,
    pub ownership: ReturnOwnership,
    pub callable: &'a TargetTypeRefV1,
}
/// Native event references remain exact protocol/member associations. They are
/// not reinterpreted as source Graph/Named values or a generic unknown payload.
pub(in crate::semantic::render::typescript) enum EventCase<'a> {
    Callback(CallbackCase<'a>),
    Native {
        index: u32,
        origin: OriginId,
        contract: &'a Revision,
        protocol: &'a str,
        completion: &'a str,
        disposal: &'a str,
    },
}
pub(in crate::semantic::render::typescript) enum ControlBody<'a> {
    HelperFrame,
    CallbackRequest(Vec<CallbackCase<'a>>),
    CallbackReturn(Vec<CallbackCase<'a>>),
    ResumeEvent(Vec<EventCase<'a>>),
    CancellationAck,
    Activation {
        result: &'a TargetTypeRefV1,
        ownership: ReturnOwnership,
    },
    CompletionSlot {
        result: &'a TargetTypeRefV1,
        ownership: ReturnOwnership,
    },
}
pub(in crate::semantic::render::typescript) struct ControlDeclaration<'a> {
    pub target: &'a ControlTypeTargetV1,
    pub body: ControlBody<'a>,
}
pub(in crate::semantic::render::typescript) struct ControlFamily<'a> {
    pub key: &'a ConcreteBindingKeyV1,
    pub frame: &'a RenderSymbolId,
    pub declarations: Vec<ControlDeclaration<'a>>,
}
fn mismatch() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
fn limit() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}
fn callback(channel: &BindingChannelV1) -> Option<CallbackCase<'_>> {
    match &channel.payload {
        BindingChannelPayloadV1::SourceCallback {
            signature,
            parameters,
            result,
            return_ownership,
            callable_type,
        } => Some(CallbackCase {
            index: channel.index,
            origin: channel.origin,
            signature,
            parameters,
            result,
            ownership: *return_ownership,
            callable: callable_type,
        }),
        BindingChannelPayloadV1::NativeEvent { .. } => None,
    }
}
fn callbacks<'a>(
    channels: &'a [BindingChannelV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<CallbackCase<'a>>, SourceTypeRenderErrorV1> {
    owner.admit_items(channels.len() as u64)?;
    let mut cases = Vec::new();
    if cases.try_reserve_exact(channels.len()).is_err() {
        return owner.reject(limit());
    }
    for channel in channels {
        owner.unit()?;
        if let Some(case) = callback(channel) {
            cases.push(case);
        }
    }
    Ok(cases)
}
/// Build actual control definitions from the independently supplied operation.
/// Candidate type records are not an output-side signature oracle.
pub(in crate::semantic::render::typescript) fn control_ir<'a>(
    operation: &'a BindingOperationInputV1<'a>,
    convention: TargetConventionV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<ControlFamily<'a>>, SourceTypeRenderErrorV1> {
    owner.poll()?;
    let Some(plan) = operation.control else {
        return if convention == TargetConventionV1::Leaf {
            Ok(None)
        } else {
            owner.reject(mismatch())
        };
    };
    if convention == TargetConventionV1::Leaf {
        return owner.reject(mismatch());
    }
    let mut has_callback = false;
    for channel in &plan.channels {
        owner.unit()?;
        has_callback |= matches!(
            channel.payload,
            BindingChannelPayloadV1::SourceCallback { .. }
        );
    }
    use ControlTypeRoleV1::*;
    let roles: &[ControlTypeRoleV1] = match convention {
        TargetConventionV1::CallbackFrame => &[
            HelperFrame,
            CallbackRequest,
            CallbackReturn,
            CancellationAck,
        ],
        TargetConventionV1::RuntimeIntrinsic if has_callback => &[
            HelperFrame,
            CallbackRequest,
            CallbackReturn,
            ResumeEvent,
            CancellationAck,
            Activation,
            CompletionSlot,
        ],
        TargetConventionV1::RuntimeIntrinsic => &[
            HelperFrame,
            ResumeEvent,
            CancellationAck,
            Activation,
            CompletionSlot,
        ],
        TargetConventionV1::Leaf => unreachable!("leaf handled above"),
    };
    if plan.types.len() != roles.len() {
        return owner.reject(mismatch());
    }
    owner.admit_items(roles.len() as u64)?;
    let mut declarations = Vec::new();
    if declarations.try_reserve_exact(roles.len()).is_err() {
        return owner.reject(limit());
    }
    for (supplied, role) in plan.types.iter().zip(roles) {
        owner.unit()?;
        if supplied.role != *role {
            return owner.reject(mismatch());
        }
        let body = match role {
            HelperFrame => ControlBody::HelperFrame,
            CallbackRequest => ControlBody::CallbackRequest(callbacks(&plan.channels, owner)?),
            CallbackReturn => ControlBody::CallbackReturn(callbacks(&plan.channels, owner)?),
            ResumeEvent => {
                owner.admit_items(plan.channels.len() as u64)?;
                let mut events = Vec::new();
                if events.try_reserve_exact(plan.channels.len()).is_err() {
                    return owner.reject(limit());
                }
                for channel in &plan.channels {
                    owner.unit()?;
                    if let Some(case) = callback(channel) {
                        events.push(EventCase::Callback(case));
                    } else if let BindingChannelPayloadV1::NativeEvent {
                        contract,
                        protocol_symbol,
                        completion_member,
                        disposal_member,
                    } = &channel.payload
                    {
                        events.push(EventCase::Native {
                            index: channel.index,
                            origin: channel.origin,
                            contract,
                            protocol: protocol_symbol,
                            completion: completion_member,
                            disposal: disposal_member,
                        });
                    }
                }
                ControlBody::ResumeEvent(events)
            }
            CancellationAck => ControlBody::CancellationAck,
            Activation => ControlBody::Activation {
                result: operation.result,
                ownership: operation.signature.return_ownership,
            },
            CompletionSlot => ControlBody::CompletionSlot {
                result: operation.result,
                ownership: operation.signature.return_ownership,
            },
        };
        declarations.push(ControlDeclaration {
            target: &supplied.target,
            body,
        });
    }
    owner.poll()?;
    Ok(Some(ControlFamily {
        key: operation.key,
        frame: &plan.frame,
        declarations,
    }))
}
