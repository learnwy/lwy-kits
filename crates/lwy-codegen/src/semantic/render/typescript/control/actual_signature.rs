//! Actual API signatures own recursive references with pre-admitted disposal.
mod planned;
use super::role_ir::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E, wire::closed_wire::*},
    target_types::*,
    validate::*,
};
pub(in crate::semantic::render::typescript) use planned::materialize_plan;

pub(in crate::semantic::render::typescript) struct ActualSignature {
    value: Option<ConcreteTargetSignatureV1>,
    parameters: Vec<TargetParameterV1>,
    returns: Option<TargetTypeRefV1>,
    cleanup: Cleanup,
}

impl Drop for ActualSignature {
    fn drop(&mut self) {
        self.value.take().discard(&mut self.cleanup);
        std::mem::take(&mut self.parameters).discard(&mut self.cleanup);
        self.returns.take().discard(&mut self.cleanup);
    }
}

impl ActualSignature {
    pub(in crate::semantic::render::typescript) fn read(&self) -> &ConcreteTargetSignatureV1 {
        self.value
            .as_ref()
            .expect("completed actual signature materialization")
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

pub(in crate::semantic::render::typescript) fn materialize(
    ir: &RoleIr<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ActualSignature, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let ReturnIr::Call { result, ownership } = &ir.returns else {
                return Err(E::ProjectionMismatch);
            };
            let mut bytes = k.key(*result)?.len();
            for parameter in &ir.parameters {
                k.unit()?;
                let ParameterIr::Source(parameter) = parameter else {
                    return Err(E::ProjectionMismatch);
                };
                bytes = bytes
                    .checked_add(k.key(&parameter.r#type)?.len())
                    .ok_or(E::Limit)?;
            }
            let capacity = bytes.checked_mul(2).ok_or(E::Limit)?;
            k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
            let mut actual = ActualSignature {
                value: None,
                parameters: Vec::new(),
                returns: None,
                cleanup: Cleanup::new(capacity)?,
            };
            k.admit_items(ir.parameters.len() as u64)
                .map_err(|_| E::Limit)?;
            actual
                .parameters
                .try_reserve_exact(ir.parameters.len())
                .map_err(|_| E::Limit)?;
            for parameter in &ir.parameters {
                k.unit()?;
                let ParameterIr::Source(parameter) = parameter else {
                    return Err(E::ProjectionMismatch);
                };
                actual.parameters.push(k.copy(*parameter)?);
            }
            actual.returns = Some(k.copy(*result)?);
            actual.value = Some(ConcreteTargetSignatureV1 {
                context: TargetContextV1::Call,
                parameters: std::mem::take(&mut actual.parameters),
                returns: actual.returns.take().expect("completed actual result copy"),
                return_ownership: *ownership,
                convention: TargetConventionV1::Leaf,
            });
            Ok(actual)
        },
        rejected,
    )
}

#[cfg(test)]
mod tests;
