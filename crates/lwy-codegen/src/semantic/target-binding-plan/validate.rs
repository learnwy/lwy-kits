//! Total index, selected instance set and independent producer/resource agreement.
use super::diagnostics::Context;
use super::semantic_inputs::SemanticInputs;
use super::*;
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as R, closed_wire::*},
};
use TargetBindingReadErrorV1 as E;
pub(super) fn keyed_equal<T: Wire, K: Wire>(
    a: &[T],
    b: &[T],
    key: impl Fn(&T) -> &K + Copy,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if a.len() != b.len() {
        return Err(E::IndexMismatch);
    }
    k.order(a, key)?;
    k.order(b, key)?;
    for value in a {
        k.unit()?;
        let found = k.find(b, key(value), key)?.ok_or(E::IndexMismatch)?;
        if !k.equal(value, found)? {
            return Err(E::IndexMismatch);
        }
    }
    Ok(())
}
fn leaf_set(
    index: &[LeafDispositionV1],
    leaves: &[String],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if index.len() != leaves.len() {
        return Err(E::IndexMismatch);
    }
    k.order(leaves, |s| s)?;
    for row in index {
        if !k.contains(leaves, &row.leaf)? {
            return Err(E::IndexMismatch);
        }
    }
    Ok(())
}
fn original<'a>(
    leaf: &str,
    inputs: &SemanticInputs<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a BindingBuiltinInputV1<'a>, E> {
    let mut found = None;
    for raw in inputs.builtins {
        k.unit()?;
        if super::syntax::same(raw.leaf, leaf, k)? {
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some(raw);
        }
    }
    found.ok_or(E::IndexMismatch)
}
fn index(
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    k.canonical(&plan.index, |r| &r.leaf)?;
    keyed_equal(&plan.index, inputs.index, |r| &r.leaf, k)?;
    leaf_set(&plan.index, inputs.catalogue_leaves, k)?;
    leaf_set(&plan.index, inputs.grammar_leaves, k)?;
    if plan.index.len() != inputs.builtins.len() {
        return Err(E::IndexMismatch);
    }
    let resource = &inputs.view;
    for row in &plan.index {
        context.at(row.origin);
        k.unit()?;
        let raw = original(&row.leaf, inputs, k)?;
        if row.leaf.is_empty()
            || !k.equal(&row.source, raw.source)?
            || !k.equal(&row.semantics, raw.semantics)?
            || !requirements_equal(&row.requirements, raw.requirements, k)?
            || k.find(&resource.origins.entries, &row.origin, |o| &o.id)?
                .is_none()
        {
            return Err(E::IndexMismatch);
        }
        k.canonical(&row.requirements, |r| &r.contract_id)?;
        use BindingBuiltinCategoryV1 as C;
        use IdentityReasonV1 as I;
        match (&raw.category, &row.disposition, &row.source) {
            (C::Type, LeafDispositionKindV1::IdentityOnly(I::Type), _)
            | (C::Constraint, LeafDispositionKindV1::IdentityOnly(I::Constraint), _)
            | (C::Schema, LeafDispositionKindV1::IdentityOnly(I::Schema), _)
            | (C::Boundary, LeafDispositionKindV1::IdentityOnly(I::Boundary), _) => {}
            (
                C::Syntax,
                LeafDispositionKindV1::SyntaxTemplate { basis, rules },
                BuiltinSourceRef::Syntax { production },
            ) => {
                if !raw.static_only || raw.signature.is_some() || !raw.requirements.is_empty() {
                    return Err(E::IndexMismatch);
                }
                let SyntaxSourceRefV1::Syntax { production: anchor } = &basis.source;
                if !super::syntax::same(production, anchor, k)?
                    || !k.equal(&basis.semantics, &row.semantics)?
                {
                    return Err(E::IndexMismatch);
                }
                let expected = super::syntax::basis(&row.leaf, basis, inputs, k)?;
                if rules.len() != expected.len() {
                    return Err(E::IndexMismatch);
                }
                for (a, b) in rules.iter().zip(expected) {
                    k.unit()?;
                    if a != b {
                        return Err(E::IndexMismatch);
                    }
                }
            }
            (
                C::Syntax,
                LeafDispositionKindV1::IdentityOnly(I::Syntax),
                BuiltinSourceRef::Syntax { .. },
            ) => {
                if matches!(row.leaf.as_str(), "FMT/interpolate" | "A/new" | "P/tuple") {
                    return Err(E::IndexMismatch);
                }
            }
            (
                C::Function | C::Constructor | C::Intrinsic,
                LeafDispositionKindV1::CallableTemplate {
                    declaration,
                    signature,
                },
                BuiltinSourceRef::Symbol(symbol),
            )
            | (
                C::Function | C::Constructor | C::Intrinsic,
                LeafDispositionKindV1::FiniteDeclarationTemplate {
                    declaration,
                    signature,
                    ..
                },
                BuiltinSourceRef::Symbol(symbol),
            ) => {
                if raw.static_only
                    || !k.equal(declaration, symbol)?
                    || !k.equal(signature, raw.signature.ok_or(E::IndexMismatch)?)?
                    || !matches!(
                        symbol.kind,
                        DeclarationKind::Function
                            | DeclarationKind::Method
                            | DeclarationKind::Case
                            | DeclarationKind::Operation
                    )
                {
                    return Err(E::IndexMismatch);
                }
            }
            (
                _,
                LeafDispositionKindV1::IdentityOnly(I::Constant),
                BuiltinSourceRef::Symbol(symbol),
            ) if symbol.kind == DeclarationKind::Constant => {}
            (C::Intrinsic, LeafDispositionKindV1::IdentityOnly(I::StaticRule), _)
                if raw.static_only => {}
            _ => return Err(E::IndexMismatch),
        }
    }
    Ok(())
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
    let mut previous: Option<(&str, Vec<u8>)> = None;
    let mut syntax_count = 0;
    for instance in &plan.instances {
        if let Some(origin) = instance.origins.first() {
            context.at(*origin);
        }
        k.unit()?;
        let canonical = super::key::canonical(&instance.key, k)?;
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
        previous = Some((&instance.leaf, key));
        let mut found = None;
        for op in inputs.operations {
            k.unit()?;
            if super::syntax::same(op.leaf, &instance.leaf, k)? {
                let key = super::key::canonical(op.key, k)?;
                if k.equal(key.get(), &instance.key)? {
                    if found.is_some() {
                        return Err(R::DuplicateKey.into());
                    }
                    found = Some(op);
                }
            }
        }
        let op = found.ok_or(E::IdentityMismatch)?;
        if !k.equal(op.signature, &instance.normalized_signature)?
            || op.visibility != instance.visibility
        {
            return Err(E::SignatureMismatch);
        }
        let signature = super::key::normalized_signature(&instance.normalized_signature, k)?;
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
                || k.find(&inputs.view.origins.entries, origin, |o| &o.id)?
                    .is_none()
            {
                return Err(R::MissingReference.into());
            }
            prior = Some(*origin);
        }
        let row = k
            .find(&plan.index, &instance.leaf, |r| &r.leaf)?
            .ok_or(E::IndexMismatch)?;
        if !k.equal(&instance.selection.contract, inputs.contract)? {
            return Err(R::HelperMismatch.into());
        }
        match instance.key.operation {
            OperationIdentityV1::Declaration(_) => {
                super::declarations::validate(instance, row, inputs, k)?
            }
            OperationIdentityV1::SyntaxFinite { .. } => {
                syntax_count += 1;
                super::syntax::validate(instance, row, inputs, k)?;
            }
        }
        super::controls::validate(instance, op, inputs, k)?;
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
        super::closure::complete(&instance.requirements, &roots, inputs.helpers, k)?;
    }
    if syntax_count != inputs.finite_helpers.len() {
        return Err(R::HelperMismatch.into());
    }
    Ok(())
}
pub(super) fn semantics(
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    k.poll().map_err(|_| R::Limit)?;
    if !super::syntax::same(&plan.schema, "lwy.target-binding-plan", k)?
        || plan.major != 1
        || plan.minor != 0
    {
        return Err(R::Encoding.into());
    }
    if !super::syntax::same(&inputs.contract.component, "lwy.app.target-binding", k)?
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
    index(plan, inputs, k, context)?;
    k.poll().map_err(|_| R::Limit)?;
    operations(plan, inputs, k, context)?;
    k.poll().map_err(|_| R::Limit)?;

    k.poll().map_err(|_| R::Limit)?;
    Ok(())
}

fn requirements_equal(
    a: &[HelperRequirement],
    b: &[HelperRequirement],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        if !k.equal(a, b)? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn validate(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    if !k.equal(&inputs.resource.admitted_data().binding, inputs.binding)? {
        return Err(R::RequestMismatch.into());
    }
    let semantic = SemanticInputs::from_final(inputs);
    semantics(plan, &semantic, k, context)?;
    super::associations::validate(plan, inputs, k, context)
}
