use super::definitions;
use crate::semantic::target_binding_plan::generated_body::checks::{adapters, artifacts, compare};
use crate::semantic::target_binding_plan::generated_body::private_hash::private_hash_engine;
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::{
    TargetBindingInputsV1, TargetBindingPlanV1, TargetBindingReadErrorV1 as E,
};
use crate::semantic::target_resource::wire::closed_wire::*;
use crate::semantic::{target_resource::*, target_types::*};
use TargetResourceReadErrorV1 as R;

pub(in crate::semantic::target_binding_plan) fn admit(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    admission: &GeneratedBodyAdmissionV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<GeneratedBodyLinkV1>, E> {
    admit_set(plan, inputs, admission, true, k)
}
/// V2 verifies the full original set before lending only genuine direct entries here.
pub(in crate::semantic::target_binding_plan) fn admit_direct_subset(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    admission: &GeneratedBodyAdmissionV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<GeneratedBodyLinkV1>, E> {
    admit_set(plan, inputs, admission, false, k)
}
fn admit_set(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    admission: &GeneratedBodyAdmissionV1<'_>,
    complete: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<GeneratedBodyLinkV1>, E> {
    if !k.equal(admission.profile.profile, &inputs.package.profile)? {
        return Err(R::RequestMismatch.into());
    }
    if admission.profile.mode == GeneratedBodyProfileModeV1::Structural {
        if admission.profile.factory_link.is_some()
            || !admission.links.is_empty()
            || !admission.factories.is_empty()
            || !admission.definitions.is_empty()
            || !admission.emissions.is_empty()
        {
            return Err(R::HelperMismatch.into());
        }
        return Ok(Vec::new());
    }
    let capability = admission.profile.factory_link.ok_or(R::HelperMismatch)?;
    artifacts::revision(admission.profile.contract, k)?;
    if !k.equal(&capability.contract, admission.profile.contract)?
        || admission.factories.is_empty()
        || admission.factories.len() != admission.links.len()
    {
        return Err(R::HelperMismatch.into());
    }
    // Public ABI/signature metadata must already belong to this immutable request.
    // New linking inputs cannot append a provider contract after preparation.
    k.order(admission.contracts, |contract| &contract.id)?;
    for contract in admission.contracts {
        let frozen = k
            .find(
                &inputs.resource.admitted_data().request.helper_contracts,
                &contract.id,
                |c| &c.id,
            )?
            .ok_or(R::HelperMismatch)?;
        if !k.equal(contract, frozen)? {
            return Err(R::HelperMismatch.into());
        }
    }
    if complete {
        definitions::complete(plan, inputs, admission.definitions, k)?;
    }
    private_hash_engine::complete(admission, inputs, k)?;
    let mut count = 0usize;
    for link in admission.links {
        k.unit()?;
        count = count.checked_add(link.entries.len()).ok_or(R::Limit)?;
    }
    if count != admission.definitions.len() || count != admission.emissions.len() {
        return Err(R::SymbolMismatch.into());
    }
    for (index, link) in admission.links.iter().enumerate() {
        k.unit()?;
        if !k.equal(link.binding, inputs.binding)?
            || !k.equal(link.profile, admission.profile.profile)?
            || !k.equal(link.contract, admission.profile.contract)?
            || !k.equal(&link.capability.contract, &capability.contract)?
        {
            return Err(R::RequestMismatch.into());
        }
        let mut matched = 0usize;
        for factory in admission.factories {
            k.unit()?;
            if k.equal(factory.export, &link.factory.target)? {
                if !k.equal(factory.signature_contract, admission.profile.contract)?
                    || !compare::declaration(factory.declaration, link.factory, k)?
                {
                    return Err(R::SymbolMismatch.into());
                }
                matched = matched.checked_add(1).ok_or(R::Limit)?;
            }
        }
        if matched != 1
            || link.factory.kind != GeneratedBodyDeclarationKindV1::FactoryExport
            || link.factory.visibility != TargetVisibilityV1::Public
        {
            return Err(R::SymbolMismatch.into());
        }
        artifacts::declaration(link.factory, inputs, k)?;
        artifacts::namespace(link.factory, inputs, k)?;
        for prior in &admission.links[..index] {
            if artifacts::same_namespace(&prior.factory.target, &link.factory.target, k)? {
                return Err(R::DuplicateKey.into());
            }
        }
        for (entry_index, entry) in link.entries.iter().enumerate() {
            k.unit()?;
            entry_link(link, entry, admission, inputs, k)?;
            for (prior_group_index, prior_group) in admission.links[..=index].iter().enumerate() {
                let prior_entries = if prior_group_index == index {
                    &prior_group.entries[..entry_index]
                } else {
                    prior_group.entries
                };
                for prior in prior_entries {
                    k.unit()?;
                    if compare::entry(entry.entry, prior.entry, k)?
                        || artifacts::same_namespace(
                            &entry.implementation.target,
                            &prior.implementation.target,
                            k,
                        )?
                        || (prior_group_index == index
                            && artifacts::same_member(entry.member_path, prior.member_path, k)?)
                    {
                        return Err(R::DuplicateKey.into());
                    }
                }
            }
            for factory in admission.links {
                if artifacts::same_namespace(
                    &entry.implementation.target,
                    &factory.factory.target,
                    k,
                )? {
                    return Err(E::NameCollision);
                }
            }
        }
    }
    // Copy only after the entire independently required set has passed. Each recursive
    // component uses existing Owned<T>; a stop unwinds already copied components safely.
    let mut result = owned::reserve(admission.links.len(), k)?;
    for link in admission.links {
        result.push(GeneratedBodyLinkV1::copy(link, k)?);
    }
    Ok(result)
}

fn entry_link(
    group: &GeneratedBodyLinkInputV1<'_>,
    link: &GeneratedBodyEntryLinkInputV1<'_>,
    admission: &GeneratedBodyAdmissionV1<'_>,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut expected = None;
    for definition in admission.definitions {
        k.unit()?;
        if compare::entry(link.entry, definition.entry, k)? {
            if expected.is_some() {
                return Err(R::DuplicateKey.into());
            }
            expected = Some(definition);
        }
    }
    let expected = expected.ok_or(R::MissingReference)?;
    if !compare::signature(link.signature, expected.signature, k)?
        || !k.equal(&group.factory.target, expected.factory)?
        || !k.equal(&link.implementation.target, expected.implementation)?
        || link.implementation.origin != expected.origin
        || !compare::path(link.member_path, expected.member_path, k)?
        || !compare::adapter(link.wrapper, expected.wrapper, k)?
        || !compare::adapters(link.helpers, expected.helpers, k)?
        || !compare::control(link.control, expected.control, k)?
    {
        return Err(R::SymbolMismatch.into());
    }
    let mut actual = None;
    for emission in admission.emissions {
        k.unit()?;
        if compare::entry(link.entry, emission.entry, k)? {
            if actual.is_some() {
                return Err(R::DuplicateKey.into());
            }
            actual = Some(emission);
        }
    }
    let actual = actual.ok_or(R::MissingReference)?;
    if !compare::signature(link.signature, actual.signature, k)?
        || !compare::declaration(group.factory, actual.factory, k)?
        || !compare::declaration(link.implementation, actual.implementation, k)?
        || !compare::path(link.member_path, actual.member_path, k)?
        || !compare::adapter(link.wrapper, actual.wrapper, k)?
        || !compare::adapters(link.helpers, actual.helpers, k)?
        || !compare::control(link.control, actual.control, k)?
    {
        return Err(R::SymbolMismatch.into());
    }
    private_hash_engine::entry(link, actual, expected, admission, inputs, k)?;
    if link.implementation.kind != GeneratedBodyDeclarationKindV1::Implementation {
        return Err(R::SymbolMismatch.into());
    }
    artifacts::declaration(link.implementation, inputs, k)?;
    artifacts::namespace(link.implementation, inputs, k)?;
    artifacts::member(link.member_path, inputs.name_limits, k)?;
    if !compare::signature(link.signature, link.wrapper.signature, k)? {
        return Err(R::HelperMismatch.into());
    }
    if artifacts::same_namespace(&link.wrapper.binding.target, &link.implementation.target, k)?
        || artifacts::same_namespace(&link.wrapper.binding.target, &group.factory.target, k)?
    {
        return Err(R::HelperMismatch.into());
    }
    adapters::validate(link.wrapper, admission.wrappers, admission, inputs, k)?;
    for (index, helper) in link.helpers.iter().enumerate() {
        k.unit()?;
        for prior in &link.helpers[..index] {
            if compare::adapter(*helper, *prior, k)? {
                return Err(R::DuplicateKey.into());
            }
        }
        adapters::validate(*helper, admission.helpers, admission, inputs, k)?;
    }
    Ok(())
}
