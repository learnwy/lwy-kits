//! Four closed finite syntax laws; no fabricated source declaration or runtime parser.
use super::super::semantic_inputs::SemanticInputs;
use super::super::*;
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
use TargetBindingReadErrorV1 as E;
pub(in crate::semantic::target_binding_plan) fn same(
    a: &str,
    b: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(k.compare_bytes(a.as_bytes(), b.as_bytes())
        .map_err(|_| R::Limit)?
        .is_eq())
}
pub(in crate::semantic::target_binding_plan) fn basis(
    leaf: &str,
    basis: &SyntaxBasisV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'static [SyntaxRuleV1], E> {
    use SyntaxRuleV1::*;
    let (production, rules): (&str, &[SyntaxRuleV1]) = match leaf {
        "FMT/interpolate" => ("FormatTemplateCall", &[FormatInterpolate]),
        "A/new" => ("ArrayExpr", &[ArrayConstruct]),
        "P/tuple" => ("TupleExpr", &[TupleConstruct, TupleProject]),
        _ => return Err(E::IdentityMismatch),
    };
    let SyntaxSourceRefV1::Syntax { production: actual } = &basis.source;
    if !same(actual, production, k)?
        || !k.equal(&basis.library, inputs.library)?
        || !k.equal(&basis.projection, inputs.contract)?
        || !same(
            &basis.grammar.path,
            "contracts/grammar-interface-freeze.md",
            k,
        )?
    {
        return Err(E::IdentityMismatch);
    }
    let actual = k
        .find(inputs.resources, &basis.grammar.path, |r| &r.path)?
        .ok_or(R::MissingReference)?;
    if !k.equal(actual, &basis.grammar)? {
        return Err(E::IdentityMismatch);
    }
    match (&basis.intrinsic_rules, leaf) {
        (Some(resource), "FMT/interpolate") => {
            if !same(&resource.path, "admission-rules.json", k)? {
                return Err(E::IdentityMismatch);
            }
            let actual = k
                .find(inputs.resources, &resource.path, |r| &r.path)?
                .ok_or(R::MissingReference)?;
            if !k.equal(actual, resource)? {
                return Err(E::IdentityMismatch);
            }
        }
        (None, "A/new" | "P/tuple") => {}
        _ => return Err(E::IdentityMismatch),
    }
    Ok(rules)
}
#[path = "syntax_format.rs"]
mod formatting;
use formatting::{format, has_scalar};
pub(in crate::semantic::target_binding_plan) fn signature(
    leaf: &str,
    key: &ConcreteBindingKeyV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let OperationIdentityV1::SyntaxFinite {
        basis: actual,
        rule,
    } = &key.operation
    else {
        return Err(E::IdentityMismatch);
    };
    let rules = basis(leaf, actual, inputs, k)?;
    if !rules.contains(rule) {
        return Err(E::IdentityMismatch);
    }
    let s = &key.signature;
    if !s.type_parameters.is_empty()
        || !s.const_parameters.is_empty()
        || !s.codec_profile_parameters.is_empty()
        || s.call_mode != DeclCallMode::Sync
        || !s.effects.is_empty()
        || s.return_ownership != ReturnOwnership::Value
    {
        return Err(E::SignatureMismatch);
    }
    for parameter in &s.parameters {
        k.unit()?;
        if parameter.ownership != Ownership::Value {
            return Err(E::SignatureMismatch);
        }
    }
    match (rule, &key.finite_call) {
        (SyntaxRuleV1::FormatInterpolate, FiniteCallV1::Format(plan)) => {
            if !key.arguments.is_empty() {
                return Err(E::SignatureMismatch);
            }
            format(plan, s, inputs, k)?;
        }
        (SyntaxRuleV1::ArrayConstruct, FiniteCallV1::ArrayConstruct) => {
            let [DeclArgument::Type(element), DeclArgument::Length(length)] =
                key.arguments.as_slice()
            else {
                return Err(E::SignatureMismatch);
            };
            if *length != s.parameters.len() as u64 {
                return Err(E::SignatureMismatch);
            }
            for p in &s.parameters {
                if !k.equal(&p.ty, element)? {
                    return Err(E::SignatureMismatch);
                }
            }
            let DeclType::Named { symbol, args } = &s.returns else {
                return Err(E::SignatureMismatch);
            };
            if !k.equal(symbol, inputs.array)? || !k.equal(args, &key.arguments)? {
                return Err(E::SignatureMismatch);
            }
        }
        (SyntaxRuleV1::TupleConstruct, FiniteCallV1::TupleConstruct) => {
            if s.parameters.len() != key.arguments.len() {
                return Err(E::SignatureMismatch);
            }
            for (p, arg) in s.parameters.iter().zip(&key.arguments) {
                let DeclArgument::Type(ty) = arg else {
                    return Err(E::SignatureMismatch);
                };
                if !k.equal(&p.ty, ty)? {
                    return Err(E::SignatureMismatch);
                }
            }
            if s.parameters.is_empty() {
                if !has_scalar(&s.returns, ScalarKind::Unit, inputs, k)? {
                    return Err(E::SignatureMismatch);
                }
            } else {
                let DeclType::Tuple(values) = &s.returns else {
                    return Err(E::SignatureMismatch);
                };
                if values.len() != s.parameters.len() {
                    return Err(E::SignatureMismatch);
                }
                for (ty, p) in values.iter().zip(&s.parameters) {
                    if !k.equal(ty, &p.ty)? {
                        return Err(E::SignatureMismatch);
                    }
                }
            }
        }
        (SyntaxRuleV1::TupleProject, FiniteCallV1::TupleProject(index)) => {
            let [
                DeclArgument::Type(DeclType::Tuple(values)),
                DeclArgument::Length(length),
            ] = key.arguments.as_slice()
            else {
                return Err(E::SignatureMismatch);
            };
            if *length != u64::from(*index) || s.parameters.len() != 1 {
                return Err(E::SignatureMismatch);
            }
            let DeclType::Tuple(receiver) = &s.parameters[0].ty else {
                return Err(E::SignatureMismatch);
            };
            if !k.equal(receiver, values)?
                || !k.equal(
                    values.get(*index as usize).ok_or(E::SignatureMismatch)?,
                    &s.returns,
                )?
            {
                return Err(E::SignatureMismatch);
            }
        }
        _ => return Err(E::IdentityMismatch),
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn validate(
    instance: &BindingInstanceV1,
    row: &LeafDispositionV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let OperationIdentityV1::SyntaxFinite { basis, rule } = &instance.key.operation else {
        return Err(E::IdentityMismatch);
    };
    let LeafDispositionKindV1::SyntaxTemplate {
        basis: expected,
        rules,
    } = &row.disposition
    else {
        return Err(E::IdentityMismatch);
    };
    if !matches!(instance.signature_basis, SignatureBasisV1::CheckedSyntax)
        || instance.visibility != TargetVisibilityV1::CompilerPrivate
        || !k.equal(basis, expected)?
        || !rules.contains(rule)
        || !k.equal(&basis.semantics, &row.semantics)?
    {
        return Err(E::IdentityMismatch);
    }
    signature(&instance.leaf, &instance.key, inputs, k)?;
    let mut found = None;
    for input in inputs.finite_helpers {
        k.unit()?;
        if same(&input.body.leaf, &instance.leaf, k)? && k.equal(&input.body.key, &instance.key)? {
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some(input);
        }
    }
    let actual = found.ok_or(R::HelperMismatch)?;
    let helper_inputs = FiniteSyntaxHelperInputsV1 {
        contract: inputs.contract,
        package: inputs.package,
        implementation: actual.package,
        dependencies: actual.dependencies,
        path: actual.path,
        origins: &instance.origins,
    };
    let helper =
        super::super::finite_helper::project(inputs.view.request, actual.body, &helper_inputs, k)?;
    let (_, contract) =
        super::super::closure::requirement(&instance.selection.requirement, inputs.helpers, k)?;
    if !k.equal(helper.contract(), contract)?
        || !k.equal(helper.requirement(), &instance.selection.requirement)?
        || !same(&instance.selection.symbol_id, "operation", k)?
        || !k.equal(&instance.selection.declaration, &instance.key.signature)?
        || !k.equal(actual.package, &instance.selection.target.package)?
    {
        return Err(R::HelperMismatch.into());
    }
    let BoundaryAbi::LanguageModule { contract } = &instance.selection.abi else {
        return Err(R::HelperMismatch.into());
    };
    if !k.equal(contract, inputs.contract)? {
        return Err(R::HelperMismatch.into());
    }
    if let Some(final_input) = inputs.final_input {
        let resource = final_input.resource.admitted_data();
        let artifact = k
            .find(&resource.artifacts, &helper.artifact().path, |a| &a.path)?
            .ok_or(R::Integrity)?;
        let bytes = final_input.artifacts.get(actual.path).ok_or(R::Integrity)?;
        if !k.equal(&artifact.content, &helper.artifact().content)?
            || artifact.bytes != bytes.len() as u64
            || !k
                .compare_bytes(bytes, &helper.artifact().bytes)
                .map_err(|_| R::Limit)?
                .is_eq()
        {
            return Err(R::Integrity.into());
        }
    }
    Ok(())
}
