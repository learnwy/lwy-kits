//! Bounded validation of the helper declaration projection.
use super::{Budget, RenderRejected, ValidationIssue, values::*};
use crate::semantic::{graph::DeclarationKind, request::*};
use std::collections::BTreeSet;
pub(super) fn validate(
    signature: &DeclSignature,
    budget: &mut Budget,
) -> Result<(), RenderRejected> {
    let mut signatures = vec![signature];
    while let Some(sig) = signatures.pop() {
        budget.charge(
            1 + sig.type_parameters.len()
                + sig.const_parameters.len()
                + sig.codec_profile_parameters.len()
                + sig.parameters.len()
                + sig.effects.len(),
        )?;
        let mut names = BTreeSet::new();
        for name in sig
            .type_parameters
            .iter()
            .map(|p| &p.name)
            .chain(sig.const_parameters.iter().map(|p| &p.name))
            .chain(&sig.codec_profile_parameters)
        {
            require(ident(name) && names.insert(name), ValidationIssue::Helper)?;
        }
        let mut parameters = BTreeSet::new();
        require(
            sig.parameters
                .iter()
                .all(|p| ident(&p.name) && parameters.insert(&p.name)),
            ValidationIssue::Helper,
        )?;
        let mut ops = BTreeSet::new();
        require(
            sig.effects.iter().all(|o| operation(o) && ops.insert(o)),
            ValidationIssue::Helper,
        )?;
        let mut types = vec![&sig.returns];
        types.extend(sig.parameters.iter().map(|p| &p.ty));
        for p in &sig.type_parameters {
            budget.charge(p.bounds.len())?;
            for b in &p.bounds {
                require(
                    symbol(&b.trait_symbol) && b.trait_symbol.kind == DeclarationKind::Trait,
                    ValidationIssue::Helper,
                )?;
                types.extend(&b.arguments);
            }
        }
        while let Some(ty) = types.pop() {
            budget.charge(1)?;
            match ty {
                DeclType::Parameter(i) => require(
                    (*i as usize) < sig.type_parameters.len(),
                    ValidationIssue::Helper,
                )?,
                DeclType::SelfType => return require(false, ValidationIssue::Helper),
                DeclType::Tuple(elements) => types.extend(elements),
                DeclType::Callable(nested) => signatures.push(nested),
                DeclType::Named { symbol: s, args } => {
                    require(symbol(s), ValidationIssue::Helper)?;
                    budget.charge(args.len())?;
                    for a in args {
                        match a {
                            DeclArgument::Type(t) => types.push(t),
                            DeclArgument::LengthParameter(i) => require(
                                (*i as usize) < sig.const_parameters.len(),
                                ValidationIssue::Helper,
                            )?,
                            DeclArgument::CodecProfileParameter(i) => require(
                                (*i as usize) < sig.codec_profile_parameters.len(),
                                ValidationIssue::Helper,
                            )?,
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
