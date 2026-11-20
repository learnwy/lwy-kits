//! Total index, selected instance set and independent producer/resource agreement.
use super::super::diagnostics::Context;
use super::super::semantic_inputs::SemanticInputs;
use super::super::*;
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{
        TargetResourceReadErrorV1 as R, VerifiedAssemblyArtifacts, wire::closed_wire::*,
    },
};
use TargetBindingReadErrorV1 as E;
mod catalogue;
pub(in crate::semantic::target_binding_plan) use catalogue::PreparedCatalogue;
use catalogue::index;
pub(in crate::semantic::target_binding_plan) fn keyed_equal<T: Wire, K: Wire>(
    a: &[T],
    b: &[T],
    key: impl Fn(&T) -> &K + Copy,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if a.len() != b.len() {
        return Err(E::IndexMismatch);
    }
    let left = k.ordered_keys(a, key)?;
    let right = k.ordered_keys(b, key)?;
    for (row, value) in a.iter().enumerate() {
        k.unit()?;
        let found = right.find(left.key(row), k)?.ok_or(E::IndexMismatch)?;
        if !k.equal(value, found)? {
            return Err(E::IndexMismatch);
        }
    }
    Ok(())
}
fn leaf_key(leaf: &str, k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
    let leaf = super::super::symbols::copy_text(leaf, k)?;
    Ok(k.key(&leaf)?)
}
fn operation_key(leaf: &str, canonical: &[u8], k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
    // The canonical Wire string is self-delimiting. Keep the two existing
    // byte checks independent when composing this private lookup key.
    let mut key = leaf_key(leaf, k)?;
    let visits = key.len().checked_add(canonical.len()).ok_or(R::Limit)?;
    k.admit_items(visits as u64)?;
    for _ in &key {
        k.unit()?;
    }
    key.try_reserve_exact(canonical.len())
        .map_err(|_| R::Limit)?;
    for byte in canonical {
        k.unit()?;
        key.push(*byte);
    }
    Ok(key)
}
fn operations(
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    if plan.instances.len() != inputs.operations.len() {
        return Err(E::IdentityMismatch);
    }
    let rows = k.ordered_keys(&plan.index, |row| &row.leaf)?;
    let operations = k.ordered_keys_by(inputs.operations, |op, k| {
        let normalized = super::super::key::canonical(op.key, k)?;
        let key = k.key(normalized.get())?;
        operation_key(op.leaf, &key, k)
    })?;
    let mut previous: Option<(&str, Vec<u8>)> = None;
    let mut syntax_count = 0;
    for instance in &plan.instances {
        context.stage(k, "binding_operations");
        if let Some(origin) = instance.origins.first() {
            context.at(*origin);
        }
        k.unit()?;
        let canonical = super::super::key::canonical(&instance.key, k)?;
        if !k.equal(canonical.get(), &instance.key)? {
            return Err(E::SignatureMismatch);
        }
        let key = k.key(&instance.key)?;
        if let Some((leaf, prior)) = &previous {
            let first = k
                .compare_bytes(leaf.as_bytes(), instance.leaf.as_bytes())
                .map_err(|_| R::Limit)?;
            if first.is_gt() {
                return Err(R::Encoding.into());
            }
            if first.is_eq() {
                let order = k.compare_bytes(prior, &key).map_err(|_| R::Limit)?;
                if order.is_eq() {
                    return Err(R::DuplicateKey.into());
                }
                if order.is_gt() {
                    return Err(R::Encoding.into());
                }
            }
        }
        let lookup = operation_key(&instance.leaf, &key, k)?;
        previous = Some((&instance.leaf, key));
        let op = operations.find(&lookup, k)?.ok_or(E::IdentityMismatch)?;
        if !k.equal(op.signature, &instance.normalized_signature)?
            || op.visibility != instance.visibility
        {
            return Err(E::SignatureMismatch);
        }
        let signature = super::super::key::normalized_signature(&instance.normalized_signature, k)?;
        if !k.equal(signature.get(), &instance.key.signature)? {
            return Err(E::SignatureMismatch);
        }
        if instance.origins.is_empty() {
            return Err(R::MissingReference.into());
        }
        let mut prior = None;
        for origin in &instance.origins {
            k.unit()?;
            if prior.is_some_and(|p| p >= *origin)
                || inputs.view.origins.find(*origin, k)?.is_none()
            {
                return Err(R::MissingReference.into());
            }
            prior = Some(*origin);
        }
        let leaf = k.key(&instance.leaf)?;
        let row = rows.find(&leaf, k)?.ok_or(E::IndexMismatch)?;
        if !k.equal(&instance.selection.contract, inputs.contract)? {
            return Err(R::HelperMismatch.into());
        }
        match instance.key.operation {
            OperationIdentityV1::Declaration(_) => {
                super::declarations::validate(instance, row, inputs, k)?
            }
            OperationIdentityV1::SyntaxFinite { .. } => {
                syntax_count += 1;
                super::super::syntax::validate(instance, row, inputs, k)?;
            }
        }
        context.stage(k, "binding_control");
        super::controls::validate(instance, op, inputs, k)?;
        if inputs.final_input.is_none() {
            if let (Some(actual), Some(expected)) = (&instance.control, op.control) {
                // Full frame/channels and unordered type rows already matched.
                // Preparation also requires the independent type role order.
                for (actual, expected) in actual.types.iter().zip(&expected.types) {
                    k.unit()?;
                    if actual.role != expected.role {
                        return Err(E::ControlMismatch);
                    }
                }
            }
        }
        context.stage(k, "binding_closure");
        let mut roots = Vec::new();
        let count = row
            .requirements
            .len()
            .checked_add(op.requirements.len())
            .and_then(|n| n.checked_add(1))
            .ok_or(R::Limit)?;
        roots.try_reserve_exact(count).map_err(|_| R::Limit)?;
        for root in row
            .requirements
            .iter()
            .chain(op.requirements)
            .chain(std::iter::once(&instance.selection.requirement))
        {
            k.unit()?;
            roots.push(k.copy(root)?);
        }
        super::super::closure::complete(&instance.requirements, &roots, inputs.helpers, k)?;
    }
    if syntax_count != inputs.finite_helpers.len() {
        return Err(R::HelperMismatch.into());
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn semantics(
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    semantics_with_catalogue(plan, inputs, k, context, |k| {
        index(plan, inputs, k, context)
    })
}

fn semantics_with_catalogue(
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
    catalogue: impl FnOnce(&mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<(), E> {
    k.poll().map_err(|_| R::Limit)?;
    if !super::super::syntax::same(&plan.schema, "lwy.target-binding-plan", k)?
        || plan.major != 1
        || plan.minor != super::declaration_association::minor(inputs.index)
    {
        return Err(R::Encoding.into());
    }
    if !super::super::syntax::same(&inputs.contract.component, "lwy.app.target-binding", k)?
        || inputs.contract.major != 1
        || inputs.contract.minor != 0
        || inputs.contract.patch != 0
        || !k.equal(&plan.contract, inputs.contract)?
        || !k.equal(&plan.binding, inputs.binding)?
        || !k.equal(&plan.library, inputs.library)?
        || !k.equal(&plan.bundle_content, inputs.bundle_content)?
    {
        return Err(R::RequestMismatch.into());
    }
    let resource = &inputs.view;
    if !k.equal(&inputs.package.profile.revision, &inputs.binding.profile)?
        || inputs.package.symbol_limit == 0
        || inputs.name_limits.token == 0
        || inputs.name_limits.qualified == 0
        || inputs.name_limits.path == 0
    {
        return Err(R::RequestMismatch.into());
    }
    keyed_equal(
        inputs.helpers,
        &resource.request.helper_contracts,
        |h| &h.id,
        k,
    )?;
    k.order(inputs.resources, |r| &r.path)?;
    context.stage(k, "binding_catalogue");
    catalogue(k)?;
    k.poll().map_err(|_| R::Limit)?;
    context.stage(k, "binding_operation_index");
    operations(plan, inputs, k, context)?;
    k.poll().map_err(|_| R::Limit)?;
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn validate(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    validate_with_catalogue(plan, inputs, None, k, context, |semantic, k| {
        index(plan, semantic, k, context)
    })
}

pub(in crate::semantic::target_binding_plan) fn validate_with_catalogue(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    files: Option<&VerifiedAssemblyArtifacts<'_>>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
    catalogue: impl FnOnce(&SemanticInputs<'_>, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<(), E> {
    if !k.equal(&inputs.resource.admitted_data().binding, inputs.binding)? {
        return Err(R::RequestMismatch.into());
    }
    let semantic = SemanticInputs::from_final(inputs);
    semantics_with_catalogue(plan, &semantic, k, context, |k| catalogue(&semantic, k))?;
    context.stage(k, "binding_final_associations");
    super::associations::validate(plan, inputs, files, k, context)
}

mod static_functions;
