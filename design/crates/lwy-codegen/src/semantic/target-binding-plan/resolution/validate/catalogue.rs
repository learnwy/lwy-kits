//! Catalogue admission and the exact original builtin rows needed again on B.
use super::*;
use crate::semantic::target_resource::{AdmittedProjectionSource, PreparedProjectionSource};
use std::cell::OnceCell;

#[cfg(test)]
#[path = "matching_tests.rs"]
mod matching_tests;

enum FinalCheck<'a> {
    Association(&'a BindingBuiltinInputV1<'a>),
    StaticCallable(&'a BindingBuiltinInputV1<'a>),
}

pub(in crate::semantic::target_binding_plan) struct PreparedCatalogue<'a> {
    facts: &'a TargetBindingPreInputsV1<'a>,
    source: Option<PreparedProjectionSource<'a>>,
    final_checks: Vec<Option<FinalCheck<'a>>>,
    byte_limit: u64,
}

impl<'a> PreparedCatalogue<'a> {
    pub(in crate::semantic::target_binding_plan) fn prepare(
        plan: &TargetBindingPlanV1,
        inputs: &SemanticInputs<'_>,
        facts: &'a TargetBindingPreInputsV1<'a>,
        source: Option<PreparedProjectionSource<'a>>,
        k: &mut Kernel<'_, '_>,
        context: &Context,
    ) -> Result<Self, E> {
        k.unit()?;
        if !same_facts(inputs, facts) {
            return Err(E::IndexMismatch);
        }
        let byte_limit = k.byte_limit();
        let mut final_checks = Vec::new();
        super::semantics_with_catalogue(plan, inputs, k, context, |k| {
            k.admit_items(plan.index.len() as u64)?;
            final_checks
                .try_reserve_exact(plan.index.len())
                .map_err(|_| R::Limit)?;
            inspect_index(
                plan,
                inputs,
                facts.builtins,
                k,
                context,
                Some(&mut final_checks),
            )
        })?;
        Ok(Self {
            facts,
            source,
            final_checks,
            byte_limit,
        })
    }

    pub(in crate::semantic::target_binding_plan) fn facts(
        &self,
    ) -> &'a TargetBindingPreInputsV1<'a> {
        self.facts
    }

    pub(in crate::semantic::target_binding_plan) fn projection_source(
        &self,
    ) -> Option<PreparedProjectionSource<'a>> {
        self.source
    }

    pub(in crate::semantic::target_binding_plan) fn validate_final(
        &self,
        plan: &TargetBindingPlanV1,
        inputs: &SemanticInputs<'_>,
        admitted: Option<&AdmittedProjectionSource<'_>>,
        k: &mut Kernel<'_, '_>,
        context: &Context,
    ) -> Result<(), E> {
        k.unit()?;
        if k.byte_limit() < self.byte_limit || !same_facts(inputs, self.facts) {
            return index(plan, inputs, k, context);
        }
        if plan.index.len() != self.final_checks.len() {
            return Err(E::IndexMismatch);
        }
        // The catalogue reads only original facts, declarations and request
        // origins. Independent admission matched those origins in B, and the
        // retained projection supplies the same declarations.
        if matches!((self.source, admitted, inputs.final_input),
            (Some(source), Some(admitted), Some(actual)) if admitted.matches(source, actual.resource))
        {
            return Ok(());
        }
        let declarations = OnceCell::new();
        for (row, check) in plan.index.iter().zip(&self.final_checks) {
            context.at(row.origin);
            k.unit()?;
            if inputs.view.origins.find(row.origin, k)?.is_none() {
                return Err(E::IndexMismatch);
            }
            match check {
                Some(FinalCheck::Association(raw)) => {
                    super::super::super::declaration_association::validate_index(
                        row, raw, inputs, k,
                    )?;
                }
                Some(FinalCheck::StaticCallable(raw)) => {
                    super::static_functions::validate_with_lookup(
                        row,
                        raw,
                        &inputs.view,
                        k,
                        |symbol, k| {
                            let index = match declarations.get() {
                                Some(index) => index,
                                None => {
                                    // B already admitted this immutable table in canonical order.
                                    let built = k
                                        .ordered_keys(inputs.view.declarations, |row| {
                                            &row.symbol
                                        })?;
                                    declarations.get_or_init(|| built)
                                }
                            };
                            let key = k.key(symbol)?;
                            index.find(&key, k)
                        },
                    )?;
                }
                None => {}
            }
        }
        Ok(())
    }
}

fn same_facts(inputs: &SemanticInputs<'_>, facts: &TargetBindingPreInputsV1<'_>) -> bool {
    std::ptr::eq(inputs.index, facts.index)
        && std::ptr::eq(inputs.catalogue_leaves, facts.catalogue_leaves)
        && std::ptr::eq(inputs.grammar_leaves, facts.grammar_leaves)
        && std::ptr::eq(inputs.builtins, facts.builtins)
        && std::ptr::eq(inputs.library, facts.library)
        && std::ptr::eq(inputs.contract, facts.contract)
        && std::ptr::eq(inputs.resources, facts.resources)
}

fn leaf_set(
    index: &[LeafDispositionV1],
    leaves: &[String],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if index.len() != leaves.len() {
        return Err(E::IndexMismatch);
    }
    let ordered = k.ordered_keys(leaves, |s| s)?;
    for row in index {
        let key = k.key(&row.leaf)?;
        if ordered.find(&key, k)?.is_none() {
            return Err(E::IndexMismatch);
        }
    }
    Ok(())
}

pub(super) fn index(
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    inspect_index(plan, inputs, inputs.builtins, k, context, None)
}

fn inspect_index<'a>(
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    builtins: &'a [BindingBuiltinInputV1<'a>],
    k: &mut Kernel<'_, '_>,
    context: &Context,
    mut capture: Option<&mut Vec<Option<FinalCheck<'a>>>>,
) -> Result<(), E> {
    k.canonical(&plan.index, |r| &r.leaf)?;
    keyed_equal(&plan.index, inputs.index, |r| &r.leaf, k)?;
    leaf_set(&plan.index, inputs.catalogue_leaves, k)?;
    leaf_set(&plan.index, inputs.grammar_leaves, k)?;
    if plan.index.len() != builtins.len() {
        return Err(E::IndexMismatch);
    }
    let resource = &inputs.view;
    let originals = k.ordered_keys_by(builtins, |raw, k| leaf_key(raw.leaf, k))?;
    for row in &plan.index {
        context.at(row.origin);
        k.unit()?;
        let key = k.key(&row.leaf)?;
        let raw = originals.find(&key, k)?.ok_or(E::IndexMismatch)?;
        if row.leaf.is_empty()
            || !k.equal(&row.source, raw.source)?
            || !k.equal(&row.semantics, raw.semantics)?
            || !requirements_equal(&row.requirements, raw.requirements, k)?
            || resource.origins.find(row.origin, k)?.is_none()
        {
            return Err(E::IndexMismatch);
        }
        k.canonical(&row.requirements, |r| &r.contract_id)?;
        let final_check = disposition(row, raw, inputs, k)?;
        if let Some(rows) = capture.as_deref_mut() {
            k.unit()?;
            rows.push(final_check);
        }
    }
    Ok(())
}

fn disposition<'a>(
    row: &LeafDispositionV1,
    raw: &'a BindingBuiltinInputV1<'a>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<FinalCheck<'a>>, E> {
    use BindingBuiltinCategoryV1 as C;
    use IdentityReasonV1 as I;
    match (&raw.category, &row.disposition, &row.source) {
        (
            C::Function | C::Constructor | C::Intrinsic,
            LeafDispositionKindV1::AssociatedDeclarationTemplate { .. },
            BuiltinSourceRef::Symbol(_),
        ) => {
            super::super::super::declaration_association::validate_index(row, raw, inputs, k)?;
            return Ok(Some(FinalCheck::Association(raw)));
        }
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
            if !super::super::super::syntax::same(production, anchor, k)?
                || !k.equal(&basis.semantics, &row.semantics)?
            {
                return Err(E::IndexMismatch);
            }
            // Catalogue basis uses only the original library, contract and resource
            // references. Concrete syntax operations still validate against B.
            let expected = super::super::super::syntax::basis(&row.leaf, basis, inputs, k)?;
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
                || (matches!(
                    &row.disposition,
                    LeafDispositionKindV1::CallableTemplate { .. }
                ) && raw.category != C::Intrinsic
                    && super::super::super::declarations::conversion::mode(symbol, inputs, k)?
                        .is_some())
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
        (_, LeafDispositionKindV1::IdentityOnly(I::Constant), BuiltinSourceRef::Symbol(symbol))
            if symbol.kind == DeclarationKind::Constant => {}
        (
            C::Function,
            LeafDispositionKindV1::IdentityOnly(I::StaticRule),
            BuiltinSourceRef::Symbol(_),
        ) => {
            super::static_functions::validate(row, raw, &inputs.view, k)?;
            return Ok(Some(FinalCheck::StaticCallable(raw)));
        }
        (C::Intrinsic, LeafDispositionKindV1::IdentityOnly(I::StaticRule), _)
            if raw.static_only => {}
        _ => return Err(E::IndexMismatch),
    }
    Ok(None)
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
