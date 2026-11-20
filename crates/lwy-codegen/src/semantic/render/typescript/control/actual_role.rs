//! Output-side role records are materialized from emitted ABI IR with reserved cleanup.
use super::role_ir::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E, wire::closed_wire::*},
    target_types::*,
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
/// An actual emission record, never a copy of the expected plan's role signature.
pub(in crate::semantic::render::typescript) struct ActualRole {
    role: Option<BindingRoleV1>,
    parameters: Vec<BindingParameterV1>,
    returns: Option<BindingReturnV1>,
    cleanup: Cleanup,
}
impl Drop for ActualRole {
    fn drop(&mut self) {
        self.role.take().discard(&mut self.cleanup);
        std::mem::take(&mut self.parameters).discard(&mut self.cleanup);
        self.returns.take().discard(&mut self.cleanup);
    }
}
impl ActualRole {
    pub(in crate::semantic::render::typescript) fn declaration(&self) -> &BindingRoleV1 {
        self.role
            .as_ref()
            .expect("completed actual role materialization")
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
fn reserve(ir: &RoleIr<'_>, k: &mut Kernel<'_, '_>) -> Result<Cleanup, E> {
    // Each recursive source reference is adopted once in the actual record.
    // Wire bytes bound its full node frontier, including wide argument vectors.
    // No recursive source reference is copied before both disposal reserves exist.
    let mut bytes = 0usize;
    for parameter in &ir.parameters {
        k.unit()?;
        let reference = match parameter {
            ParameterIr::Source(parameter) => Some(&parameter.r#type),
            ParameterIr::Activation { result, .. } => Some(*result),
            _ => None,
        };
        if let Some(reference) = reference {
            bytes = bytes.checked_add(k.key(reference)?.len()).ok_or(E::Limit)?;
        }
    }
    if let ReturnIr::Call { result, .. } | ReturnIr::HelperStep { result, .. } = &ir.returns {
        bytes = bytes.checked_add(k.key(*result)?.len()).ok_or(E::Limit)?;
    }
    let capacity = bytes.checked_mul(2).ok_or(E::Limit)?;
    k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
    Cleanup::new(capacity)
}
/// The symbol/ABI come from actual selected declaration/import placement. Its
/// source/control signature is derived exclusively from the actual syntax IR.
pub(in crate::semantic::render::typescript) fn actual_role(
    ir: &RoleIr<'_>,
    target: &TargetSymbol,
    abi: &BoundaryAbi,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ActualRole, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let cleanup = reserve(ir, k)?;
            let mut output = ActualRole {
                role: None,
                parameters: Vec::new(),
                returns: None,
                cleanup,
            };
            k.admit_items(ir.parameters.len() as u64)
                .map_err(|_| E::Limit)?;
            output
                .parameters
                .try_reserve_exact(ir.parameters.len())
                .map_err(|_| E::Limit)?;
            for parameter in &ir.parameters {
                k.unit()?;
                let parameter = match parameter {
                    ParameterIr::Source(parameter) => BindingParameterV1::Source {
                        r#type: k.copy(&parameter.r#type)?,
                        ownership: parameter.ownership,
                    },
                    ParameterIr::HelperFrame => BindingParameterV1::HelperFrame,
                    ParameterIr::CallbackReturn => BindingParameterV1::CallbackReturn,
                    ParameterIr::ResumeEvent => BindingParameterV1::ResumeEvent,
                    ParameterIr::CancellationAck => BindingParameterV1::CancellationAck,
                    ParameterIr::Activation {
                        frame,
                        result,
                        ownership,
                    } => BindingParameterV1::Activation {
                        frame: k.copy(*frame)?,
                        result: k.copy(*result)?,
                        return_ownership: *ownership,
                    },
                };
                // Capacity was reserved; no fallible stage/probe occurs between
                // producing a recursive child and adopting it into its cleanup owner.
                output.parameters.push(parameter);
            }
            output.returns = Some(match &ir.returns {
                ReturnIr::Call { result, ownership } => BindingReturnV1::Call {
                    result: k.copy(*result)?,
                    ownership: *ownership,
                },
                ReturnIr::HelperStep { result, ownership } => BindingReturnV1::HelperStep {
                    result: k.copy(*result)?,
                    ownership: *ownership,
                },
                ReturnIr::FrameAction => BindingReturnV1::FrameAction,
                ReturnIr::CleanupStep => BindingReturnV1::CleanupStep,
            });
            let target = k.copy(target)?;
            let abi = k.copy(abi)?;
            let returns = output.returns.take().ok_or(E::Encoding)?;
            output.role = Some(BindingRoleV1 {
                role: ir.role,
                target,
                abi,
                signature: BindingEntrySignatureV1 {
                    context: BindingEntryContextV1::Call,
                    parameters: std::mem::take(&mut output.parameters),
                    returns,
                },
            });
            Ok(output)
        },
        rejected,
    )
}
