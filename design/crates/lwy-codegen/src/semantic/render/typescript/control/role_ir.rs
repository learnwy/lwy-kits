//! Output ABI is derived from independent operation facts, not candidate signatures.
use crate::semantic::{
    graph::{RenderSymbolId, ReturnOwnership},
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::{BindingOperationInputV1, BindingRoleKindV1},
    target_resource::SourceTargetWorkV1,
    target_types::{TargetConventionV1, TargetParameterV1, TargetTypeRefV1},
};

/// Flat borrowed ABI operands; no recursive owned DTO is adopted by this IR.
pub(in crate::semantic::render::typescript) enum ParameterIr<'a> {
    Source(&'a TargetParameterV1),
    HelperFrame,
    CallbackReturn,
    ResumeEvent,
    CancellationAck,
    Activation {
        frame: &'a RenderSymbolId,
        result: &'a TargetTypeRefV1,
        ownership: ReturnOwnership,
    },
}
pub(in crate::semantic::render::typescript) enum ReturnIr<'a> {
    Call {
        result: &'a TargetTypeRefV1,
        ownership: ReturnOwnership,
    },
    HelperStep {
        result: &'a TargetTypeRefV1,
        ownership: ReturnOwnership,
    },
    FrameAction,
    CleanupStep,
}
/// One context-first ABI produced independently from the candidate role DTO.
pub(in crate::semantic::render::typescript) struct RoleIr<'a> {
    pub role: BindingRoleKindV1,
    pub parameters: Vec<ParameterIr<'a>>,
    pub returns: ReturnIr<'a>,
}
/// Ordinary API operations retain their actual concrete signature, without a
/// synthetic source declaration/key or a candidate binding-plan role.
pub(in crate::semantic::render::typescript) fn type_operation_ir<'r, 'a>(
    signature: &'a crate::semantic::target_types::ConcreteTargetSignatureV1,
    owner: &mut impl super::super::work::EmissionWork<'r>,
) -> Result<RoleIr<'a>, SourceTypeRenderErrorV1> {
    use crate::semantic::target_types::TargetContextV1;
    if signature.context != TargetContextV1::Call
        || signature.convention != TargetConventionV1::Leaf
    {
        return owner.reject(missing_control());
    }
    owner.admit_items(signature.parameters.len() as u64)?;
    let mut parameters = Vec::new();
    if parameters
        .try_reserve_exact(signature.parameters.len())
        .is_err()
    {
        return owner.reject(limit());
    }
    for parameter in &signature.parameters {
        owner.unit()?;
        parameters.push(ParameterIr::Source(parameter));
    }
    owner.poll()?;
    Ok(RoleIr {
        role: BindingRoleKindV1::Call,
        parameters,
        returns: ReturnIr::Call {
            result: &signature.returns,
            ownership: signature.return_ownership,
        },
    })
}
/// The convention is the already checked semantic preparation result. The source
/// types/ownership here come exclusively from the independent operation facts.
pub(in crate::semantic::render::typescript) fn role_ir<'a>(
    operation: &'a BindingOperationInputV1<'a>,
    convention: TargetConventionV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<RoleIr<'a>>, SourceTypeRenderErrorV1> {
    use BindingRoleKindV1::*;
    owner.poll()?;
    // Four flat roles, each with at most the source arguments plus activation.
    // Fixed-size role headers and parameter storage are admitted before adoption.
    let source_count = operation.parameters.len() as u64;
    let Some(capacity) = source_count.checked_add(10) else {
        return owner.reject(limit());
    };
    owner.admit_items(capacity)?;
    let mut initial = Vec::new();
    let Some(initial_capacity) = operation.parameters.len().checked_add(1) else {
        return owner.reject(limit());
    };
    if initial.try_reserve_exact(initial_capacity).is_err() {
        return owner.reject(limit());
    }
    for parameter in operation.parameters {
        owner.unit()?;
        initial.push(ParameterIr::Source(parameter));
    }
    let result = operation.result;
    let ownership = operation.signature.return_ownership;
    let framed = convention != TargetConventionV1::Leaf;
    if convention == TargetConventionV1::RuntimeIntrinsic {
        let Some(control) = operation.control else {
            return owner.reject(missing_control());
        };
        owner.unit()?;
        initial.push(ParameterIr::Activation {
            frame: &control.frame,
            result,
            ownership,
        });
    }
    let returns = match convention {
        TargetConventionV1::Leaf => ReturnIr::Call { result, ownership },
        TargetConventionV1::CallbackFrame => ReturnIr::HelperStep { result, ownership },
        TargetConventionV1::RuntimeIntrinsic => ReturnIr::FrameAction,
    };
    let mut roles = Vec::new();
    if roles.try_reserve_exact(if framed { 4 } else { 1 }).is_err() {
        return owner.reject(limit());
    }
    owner.unit()?;
    roles.push(RoleIr {
        role: if framed { Begin } else { Call },
        parameters: initial,
        returns,
    });
    if framed {
        let mut resume = Vec::new();
        if resume.try_reserve_exact(2).is_err() {
            return owner.reject(limit());
        }
        owner.unit()?;
        resume.push(ParameterIr::HelperFrame);
        owner.unit()?;
        resume.push(if convention == TargetConventionV1::CallbackFrame {
            ParameterIr::CallbackReturn
        } else {
            ParameterIr::ResumeEvent
        });
        let returns = if convention == TargetConventionV1::CallbackFrame {
            ReturnIr::HelperStep { result, ownership }
        } else {
            ReturnIr::FrameAction
        };
        owner.unit()?;
        roles.push(RoleIr {
            role: Resume,
            parameters: resume,
            returns,
        });
        for role in [Cancel, Ack] {
            let mut parameters = Vec::new();
            if parameters
                .try_reserve_exact(if role == Ack { 2 } else { 1 })
                .is_err()
            {
                return owner.reject(limit());
            }
            owner.unit()?;
            parameters.push(ParameterIr::HelperFrame);
            if role == Ack {
                owner.unit()?;
                parameters.push(ParameterIr::CancellationAck);
            }
            owner.unit()?;
            roles.push(RoleIr {
                role,
                parameters,
                returns: ReturnIr::CleanupStep,
            });
        }
    }
    owner.poll()?;
    Ok(roles)
}
fn limit() -> crate::semantic::validate::RenderRejected {
    use crate::semantic::validate::*;
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![RenderDiagnostic {
            code: "render.typescript.ir".into(),
            severity: Severity::Error,
            message: "TypeScript ABI storage rejected".into(),
            origin: None,
            related: vec![],
        }],
    }
}
fn missing_control() -> crate::semantic::validate::RenderRejected {
    let mut error = limit();
    error.code = crate::semantic::validate::RenderRejectCode::ContractMismatch;
    error.issue = crate::semantic::validate::ValidationIssue::Symbol;
    error
}

#[cfg(test)]
mod tests;
