//! The actual explicitly selected imports determine the target's helper roots.
use super::super::super::work::EmissionWork;
use crate::semantic::render::typescript::package::core::{model::*, output::TypeDraft};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    request::HelperRequirement,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::TargetRenderOptionsV1,
};

pub(in crate::semantic::render::typescript::package) fn emit(
    options: &TargetRenderOptionsV1,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    emit_types(options, &mut draft.output, owner)
}

pub(in crate::semantic::render::typescript::package) fn emit_types<'r>(
    options: &TargetRenderOptionsV1,
    draft: &mut TypeDraft,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    let roots = owner.with_wire(
        request,
        |k| {
            let mut roots: Vec<HelperRequirement> = Vec::new();
            k.admit_items(options.bindings.len() as u64)
                .map_err(|_| E::Limit)?;
            roots
                .try_reserve_exact(options.bindings.len())
                .map_err(|_| E::Limit)?;
            for binding in &options.bindings {
                k.unit()?;
                let mut matching = None;
                for (index, previous) in roots.iter().enumerate() {
                    k.unit()?;
                    if k.equal(&previous.contract_id, &binding.requirement.contract_id)? {
                        matching = Some(index);
                    }
                }
                if let Some(index) = matching {
                    let root = &mut roots[index];
                    if !k.equal(&root.revision, &binding.requirement.revision)? {
                        return Err(E::HelperMismatch);
                    }
                    for symbol in &binding.requirement.symbols {
                        k.unit()?;
                        if !k.contains(&root.symbols, symbol)? {
                            let capacity = root.symbols.len().checked_add(1).ok_or(E::Limit)?;
                            k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
                            root.symbols.try_reserve_exact(1).map_err(|_| E::Limit)?;
                            root.symbols.push(k.copy(symbol)?);
                        }
                    }
                } else {
                    roots.push(k.copy(&binding.requirement)?);
                }
            }
            // A selected binding carries its complete transitive requirement root.
            // Shared admission verifies the closure against the frozen contracts.
            let order = k.order(&roots, |root| &root.contract_id)?;
            let mut sorted = Vec::new();
            sorted
                .try_reserve_exact(roots.len())
                .map_err(|_| E::Limit)?;
            for index in order {
                k.unit()?;
                let root = &roots[index];
                let order = k.order(&root.symbols, |symbol| symbol)?;
                let mut symbols = Vec::new();
                symbols
                    .try_reserve_exact(root.symbols.len())
                    .map_err(|_| E::Limit)?;
                for index in order {
                    k.unit()?;
                    symbols.push(k.copy(&root.symbols[index])?);
                }
                sorted.push(HelperRequirement {
                    contract_id: k.copy(&root.contract_id)?,
                    revision: k.copy(&root.revision)?,
                    symbols,
                });
            }
            Ok(sorted)
        },
        rejected,
    )?;
    let api = owner.with_wire(request, |k| k.copy(&roots), rejected)?;
    let types = draft.write();
    types.api.requirements = api;
    types.rendered.helper_requirements = roots;
    Ok(())
}
