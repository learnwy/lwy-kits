//! Complete V2 admission joins original definitions, actual emission, candidate links and resource.
use super::*;
use crate::semantic::target_resource::CodecRuntimeResourceV1;
use crate::semantic::{
    target_binding_plan::{
        TargetBindingReadErrorV1 as E,
        generated_body::checks::{artifacts, compare},
        owner::Owned,
        *,
    },
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::TargetVisibilityV1,
};
mod direct;
mod direct_admission;
mod direct_inputs;
pub(in crate::semantic::target_binding_plan) use direct::approved_direct;
pub(in crate::semantic::target_binding_plan) use direct_inputs::with_direct;
fn adapter(
    a: GeneratedBodyAdapterInputV2<'_>,
    b: GeneratedBodyAdapterInputV2<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    match (a, b) {
        (GeneratedBodyAdapterInputV2::DirectV1(a), GeneratedBodyAdapterInputV2::DirectV1(b)) => {
            compare::adapter(a, b, k)
        }
        (GeneratedBodyAdapterInputV2::CodecV1(a), GeneratedBodyAdapterInputV2::CodecV1(b)) => {
            Ok(k.equal(a, b)?)
        }
        _ => Ok(false),
    }
}
fn helpers(
    a: &[GeneratedBodyAdapterInputV2<'_>],
    b: &[GeneratedBodyAdapterInputV2<'_>],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        k.unit()?;
        if !adapter(*a, *b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(in crate::semantic::target_binding_plan) fn admit(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    candidate: &GeneratedBodyAdmissionV2<'_>,
    codec: &CodecRuntimeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<GeneratedBodyProofV2, E> {
    let original = candidate.original;
    super::codec_definitions(
        original,
        &super::super::super::semantic_inputs::SemanticInputs::from_final(inputs),
        k,
    )?;
    if !k.equal(&codec.abi, original.codec_runtime)?
        || candidate.factories.len() != original.factories.len()
        || candidate.links.len() != original.factories.len()
        || candidate.emissions.len() != original.definitions.len()
        || candidate.codec_imports.len() != codec.imports.len()
    {
        return Err(R::RequestMismatch.into());
    }
    for (actual, resource) in candidate.codec_imports.iter().zip(&codec.imports) {
        k.unit()?;
        if !k.equal(actual, resource)? {
            return Err(R::SymbolMismatch.into());
        }
    }
    crate::semantic::target_binding_plan::codec_runtime::keys::complete::complete(
        plan,
        inputs,
        original.definitions,
        k,
    )?;
    let capability = original.profile.factory_link.ok_or(R::HelperMismatch)?;
    for expected in original.factories {
        let mut found = 0usize;
        for factory in candidate.factories {
            k.unit()?;
            if k.equal(expected.export, factory.export)? {
                found = found.checked_add(1).ok_or(R::Limit)?;
                if !k.equal(expected.signature_contract, factory.signature_contract)?
                    || !k.equal(expected.export, &factory.declaration.target)?
                    || expected.origin != factory.declaration.origin
                    || factory.declaration.kind != GeneratedBodyDeclarationKindV1::FactoryExport
                    || factory.declaration.visibility != TargetVisibilityV1::Public
                {
                    return Err(R::SymbolMismatch.into());
                }
            }
        }
        if found != 1 {
            return Err(R::MissingReference.into());
        }
    }
    let mut count = 0usize;
    for group in candidate.links {
        count = count.checked_add(group.entries.len()).ok_or(R::Limit)?;
    }
    if count != original.definitions.len() {
        return Err(R::MissingReference.into());
    }
    for (index, actual) in candidate.emissions.iter().enumerate() {
        k.unit()?;
        for previous in &candidate.emissions[..index] {
            if compare::entry(actual.entry, previous.entry, k)?
                || artifacts::same_namespace(
                    &actual.implementation.target,
                    &previous.implementation.target,
                    k,
                )?
            {
                return Err(R::DuplicateKey.into());
            }
        }
        for factory in candidate.factories {
            if artifacts::same_namespace(&actual.implementation.target, factory.export, k)? {
                return Err(E::NameCollision);
            }
        }
    }
    k.admit_items(original.definitions.len() as u64)?;
    let mut codecs = Vec::new();
    codecs
        .try_reserve_exact(original.definitions.len())
        .map_err(|_| R::Limit)?;
    let resource = inputs.resource.admitted_data();
    for (group_index, group) in candidate.links.iter().enumerate() {
        k.unit()?;
        if !k.equal(group.binding, inputs.binding)?
            || !k.equal(group.profile, original.profile.profile)?
            || !k.equal(group.contract, original.profile.contract)?
            || !k.equal(&group.capability.contract, &capability.contract)?
        {
            return Err(R::RequestMismatch.into());
        }
        artifacts::declaration(group.factory, inputs, k)?;
        artifacts::namespace(group.factory, inputs, k)?;
        for prior in &candidate.links[..group_index] {
            if artifacts::same_namespace(&prior.factory.target, &group.factory.target, k)? {
                return Err(R::DuplicateKey.into());
            }
        }
        let mut factory_count = 0usize;
        for factory in candidate.factories {
            k.unit()?;
            if k.equal(factory.export, &group.factory.target)?
                && compare::declaration(factory.declaration, group.factory, k)?
            {
                factory_count = factory_count.checked_add(1).ok_or(R::Limit)?;
            }
        }
        if factory_count != 1 {
            return Err(R::SymbolMismatch.into());
        }
        for (position, link) in group.entries.iter().enumerate() {
            k.unit()?;
            for (previous_group_index, previous_group) in
                candidate.links[..=group_index].iter().enumerate()
            {
                let entries = if previous_group_index == group_index {
                    &previous_group.entries[..position]
                } else {
                    previous_group.entries
                };
                for previous in entries {
                    k.unit()?;
                    if compare::entry(link.entry, previous.entry, k)?
                        || (previous_group_index == group_index
                            && compare::path(link.member_path, previous.member_path, k)?)
                    {
                        return Err(R::DuplicateKey.into());
                    }
                }
            }
            if !matches!(link.wrapper, GeneratedBodyAdapterInputV2::CodecV1(_)) {
                continue;
            }
            let mut required = None;
            for definition in original.definitions {
                k.unit()?;
                if compare::entry(link.entry, definition.entry, k)?
                    && required.replace(definition).is_some()
                {
                    return Err(R::DuplicateKey.into());
                }
            }
            let required = required.ok_or(R::MissingReference)?;
            let mut emitted = None;
            for actual in candidate.emissions {
                k.unit()?;
                if compare::entry(link.entry, actual.entry, k)? && emitted.replace(actual).is_some()
                {
                    return Err(R::DuplicateKey.into());
                }
            }
            let actual = emitted.ok_or(R::MissingReference)?;
            if !compare::signature(link.signature, required.signature, k)?
                || !compare::signature(link.signature, actual.signature, k)?
                || !k.equal(required.factory, &group.factory.target)?
                || !k.equal(required.implementation, &link.implementation.target)?
                || required.origin != link.implementation.origin
                || !compare::declaration(actual.factory, group.factory, k)?
                || !compare::declaration(actual.implementation, link.implementation, k)?
                || !compare::path(required.member_path, link.member_path, k)?
                || !compare::path(actual.member_path, link.member_path, k)?
                || !adapter(required.wrapper, link.wrapper, k)?
                || !adapter(actual.wrapper, link.wrapper, k)?
                || !helpers(required.helpers, link.helpers, k)?
                || !helpers(actual.helpers, link.helpers, k)?
                || !compare::control(required.control, link.control, k)?
                || !compare::control(actual.control, link.control, k)?
                || actual.private_hash.is_some()
                || link.private_hash.is_some()
                || actual.implementation.kind != GeneratedBodyDeclarationKindV1::Implementation
            {
                return Err(R::SymbolMismatch.into());
            }
            artifacts::declaration(actual.implementation, inputs, k)?;
            artifacts::namespace(actual.implementation, inputs, k)?;
            let GeneratedBodyAdapterInputV2::CodecV1(selected) = required.wrapper else {
                return Err(R::HelperMismatch.into());
            };
            let mut binding = None;
            for (index, expected) in codec.abi.bindings.iter().enumerate() {
                k.unit()?;
                if k.equal(selected, expected)? && binding.replace(index).is_some() {
                    return Err(R::DuplicateKey.into());
                }
            }
            let binding = binding.ok_or(R::MissingReference)?;
            let mut symbol = None;
            for (index, record) in resource.symbol_bindings.iter().enumerate() {
                k.unit()?;
                if k.equal(&record.target, actual.compiler_symbol)?
                    && symbol.replace(index).is_some()
                {
                    return Err(R::DuplicateKey.into());
                }
            }
            let symbol = symbol.ok_or(R::MissingReference)?;
            let registered = &resource.symbol_bindings[symbol];
            if registered.declaration_start != actual.compiler_span.start
                || registered.declaration_end != actual.compiler_span.end
                || registered.origin != actual.implementation.origin
            {
                return Err(R::SymbolMismatch.into());
            }

            let mut matched = 0usize;
            for record in &codec.symbols {
                k.unit()?;
                if record.symbol as usize == symbol && record.binding as usize == binding {
                    matched = matched.checked_add(1).ok_or(R::Limit)?;
                    if record.calls.len() != actual.codec_calls.len() {
                        return Err(R::SymbolMismatch.into());
                    }
                    for (actual, stored) in actual.codec_calls.iter().zip(&record.calls) {
                        if !k.equal(actual, stored)? {
                            return Err(R::SymbolMismatch.into());
                        }
                    }
                }
            }
            if matched != 1 {
                return Err(R::MissingReference.into());
            }
            codecs.push(super::owned::GeneratedCodecBodyEntryV2::copy(
                actual, selected, k,
            )?);
        }
    }
    let direct = direct_admission::admit(plan, inputs, candidate, k)?;
    Ok(GeneratedBodyProofV2 {
        direct,
        codecs,
        abi: Owned::copy(original.codec_runtime, k)?,
    })
}
