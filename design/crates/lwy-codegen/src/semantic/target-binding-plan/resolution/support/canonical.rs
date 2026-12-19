//! Canonical unordered tables; semantically ordered operands/channels remain unchanged.
use super::super::super::*;
use crate::semantic::{
    request::*,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
};
use TargetBindingReadErrorV1 as E;
fn canonical_requirements(
    values: &mut [HelperRequirement],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.sort(values, |r| &r.contract_id)?;
    for value in values {
        k.sort(&mut value.symbols, |s| s)?;
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn canonicalize(
    plan: &mut TargetBindingPlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if plan.minor != super::super::declaration_association::minor(&plan.index) {
        return Err(R::Encoding.into());
    }
    k.sort(&mut plan.index, |row| &row.leaf)?;
    for row in &mut plan.index {
        canonical_requirements(&mut row.requirements, k)?;
        if let LeafDispositionKindV1::AssociatedDeclarationTemplate {
            implementations, ..
        } = &mut row.disposition
        {
            k.sort(implementations, |a| &a.implementation.declaration)?;
            for implementation in implementations {
                canonical_requirements(&mut implementation.requirements, k)?;
            }
        }
    }
    for instance in &mut plan.instances {
        let mut canonical = super::super::super::key::canonical(&instance.key, k)?;
        let next = canonical.value.take().ok_or(R::Encoding)?;
        let previous = std::mem::replace(&mut instance.key, next);
        previous.discard(&mut canonical.cleanup);
        canonical_requirements(&mut instance.requirements, k)?;
        for index in 1..instance.roles.len() {
            let mut at = index;
            while at > 0 {
                k.unit()?;
                let a = instance.roles[at - 1].role as u8;
                let b = instance.roles[at].role as u8;
                if a == b {
                    return Err(R::DuplicateKey.into());
                }
                if a < b {
                    break;
                }
                instance.roles.swap(at - 1, at);
                at -= 1;
            }
        }
        if let Some(control) = &mut instance.control {
            for index in 1..control.types.len() {
                let mut at = index;
                while at > 0 {
                    k.unit()?;
                    let a = control.types[at - 1].role as u8;
                    let b = control.types[at].role as u8;
                    if a == b {
                        return Err(R::DuplicateKey.into());
                    }
                    if a < b {
                        break;
                    }
                    control.types.swap(at - 1, at);
                    at -= 1;
                }
            }
        }

        for index in 1..instance.origins.len() {
            let mut at = index;
            while at > 0 {
                k.unit()?;
                if instance.origins[at - 1] == instance.origins[at] {
                    return Err(R::DuplicateKey.into());
                }
                if instance.origins[at - 1] < instance.origins[at] {
                    break;
                }
                instance.origins.swap(at - 1, at);
                at -= 1;
            }
        }
    }
    let mut keys = Vec::new();
    keys.try_reserve_exact(plan.instances.len())
        .map_err(|_| R::Limit)?;
    for instance in &plan.instances {
        k.unit()?;
        keys.push(k.key(&instance.key)?);
    }
    for index in 1..plan.instances.len() {
        let mut at = index;
        while at > 0 {
            let previous = &plan.instances[at - 1];
            let next = &plan.instances[at];
            let order = k
                .compare_bytes(previous.leaf.as_bytes(), next.leaf.as_bytes())
                .map_err(|_| R::Limit)?;
            let order = if order.is_eq() {
                k.compare_bytes(&keys[at - 1], &keys[at])
                    .map_err(|_| R::Limit)?
            } else {
                order
            };
            if order.is_eq() {
                return Err(R::DuplicateKey.into());
            }
            if order.is_lt() {
                break;
            }
            k.unit()?;
            plan.instances.swap(at - 1, at);
            keys.swap(at - 1, at);
            at -= 1;
        }
    }
    Ok(())
}
