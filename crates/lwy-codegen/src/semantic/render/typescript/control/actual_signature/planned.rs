//! Real supplied recursive references are adopted only after complete cleanup funding.
use super::super::super::signature_plan::SignaturePlan;
use super::*;

pub(in crate::semantic::render::typescript) fn materialize_plan(
    plan: &SignaturePlan<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ActualSignature, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let mut bytes = plan.returns.key_len(k)?;
            for parameter in &plan.parameters {
                k.unit()?;
                bytes = bytes
                    .checked_add(parameter.reference.key_len(k)?)
                    .ok_or(E::Limit)?;
            }
            let capacity = bytes.checked_mul(2).ok_or(E::Limit)?;
            k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
            let mut actual = ActualSignature {
                value: None,
                parameters: vec![],
                returns: None,
                cleanup: Cleanup::new(capacity)?,
            };
            k.admit_items(plan.parameters.len() as u64)
                .map_err(|_| E::Limit)?;
            actual
                .parameters
                .try_reserve_exact(plan.parameters.len())
                .map_err(|_| E::Limit)?;
            for parameter in &plan.parameters {
                k.unit()?;
                actual.parameters.push(TargetParameterV1 {
                    r#type: parameter.reference.materialize(k)?,
                    ownership: parameter.ownership,
                });
            }
            actual.returns = Some(plan.returns.materialize(k)?);
            actual.value = Some(ConcreteTargetSignatureV1 {
                context: TargetContextV1::Call,
                parameters: std::mem::take(&mut actual.parameters),
                returns: actual.returns.take().expect("adopted planned result"),
                return_ownership: plan.return_ownership,
                convention: TargetConventionV1::Leaf,
            });
            Ok(actual)
        },
        rejected,
    )
}
