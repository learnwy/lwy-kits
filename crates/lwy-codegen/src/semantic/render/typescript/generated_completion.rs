//! Executable S6–S8 joins independent requirements with retained emission facts.
use super::{
    factory_source::{ActualFactory, ActualFactorySignature},
    output_owner::OutputOwner,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_binding_plan::*, target_resource::*,
    target_types::*, validate::*,
};

pub(super) struct FactoryEmission<'a> {
    pub actual: ActualFactory<'a>,
    pub selected_export: &'a TargetSymbol,
}

fn limit() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}

fn mismatch() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}

fn signature(actual: &ActualFactorySignature) -> GeneratedBodySignatureV1<'_> {
    match actual {
        ActualFactorySignature::Binding(role) => {
            GeneratedBodySignatureV1::Binding(&role.declaration().signature)
        }
        ActualFactorySignature::TypeOperation(signature) => {
            GeneratedBodySignatureV1::TypeOperation(signature.read())
        }
    }
}

fn reserved<T>(
    count: usize,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<T>, SourceTypeRenderErrorV1> {
    owner.admit_items(count as u64)?;
    let mut values = Vec::new();
    if values.try_reserve_exact(count).is_err() {
        return owner.reject(limit());
    }
    Ok(values)
}

/// Own all provisional emitted factories through final admission, and dispose
/// them before the final publication poll. The returned output has no body proof
/// until the shared complete-set finalizer has accepted these actual records.
pub(super) fn finish<'a>(
    prepared: PreparedTargetBindingV1<'a>,
    output: OutputOwner,
    factories: Vec<FactoryEmission<'a>>,
    requirements: &GeneratedBodyPreInputsV1<'a>,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.poll()?;
    if requirements.profile.mode != GeneratedBodyProfileModeV1::ExecutableFactory {
        return owner.reject(mismatch());
    }
    let Some(capability) = requirements.profile.factory_link else {
        return owner.reject(mismatch());
    };
    let mut count = 0usize;
    for factory in &factories {
        owner.unit()?;
        let Some(next) = count.checked_add(factory.actual.entries.len()) else {
            return owner.reject(limit());
        };
        count = next;
    }
    let mut consumer_groups = reserved(count, owner)?;
    for factory in &factories {
        for entry in &factory.actual.entries {
            owner.unit()?;
            let mut consumers = reserved(
                entry.private_hash.as_ref().map_or(0, |h| h.consumers.len()),
                owner,
            )?;
            if let Some(hash) = &entry.private_hash {
                for consumer in &hash.consumers {
                    owner.unit()?;
                    consumers.push(GeneratedPrivateHashConsumerEmissionV1 {
                        collection: consumer.collection,
                        kind: consumer.kind,
                        factory: &factory.actual.declaration,
                        member_path: &entry.member_path,
                        attachment: consumer.attachment,
                        span: &consumer.span,
                    });
                }
            }
            consumer_groups.push(consumers);
        }
    }
    let mut private_records = reserved(count, owner)?;
    let mut private_index = 0;
    for factory in &factories {
        for entry in &factory.actual.entries {
            owner.unit()?;
            private_records.push(entry.private_hash.as_ref().map(|hash| {
                GeneratedPrivateHashEngineEmissionV1 {
                    registration: hash.registration,
                    receiver: hash.receiver,
                    issuer: hash.issuer,
                    contribution: hash.contribution,
                    registration_span: &hash.registration_span,
                    consumers: &consumer_groups[private_index],
                }
            }));
            private_index += 1;
        }
    }
    let mut private_index = 0;
    let mut factory_inputs = reserved(factories.len(), owner)?;
    let mut emissions = reserved(count, owner)?;
    let mut groups = reserved(factories.len(), owner)?;
    let mut declarations = reserved(count, owner)?;
    for factory in &factories {
        owner.unit()?;
        factory_inputs.push(GeneratedBodyFactoryInputV1 {
            private_hash_calls: &factory.actual.private_hash_calls,
            export: factory.selected_export,
            signature_contract: &factory.actual.registration_contract,
            declaration: &factory.actual.declaration,
        });
        let mut group = reserved(factory.actual.entries.len(), owner)?;
        for entry in &factory.actual.entries {
            owner.unit()?;
            let ports = entry.adapters;
            let signature = signature(&entry.signature);
            emissions.push(GeneratedBodyEmissionV1 {
                entry: entry.identity.read(),
                signature,
                factory: &factory.actual.declaration,
                implementation: &entry.implementation,
                member_path: &entry.member_path,
                wrapper: ports.wrapper,
                helpers: ports.helpers,
                control: None,
                private_hash: private_records[private_index].as_ref(),
            });
            group.push(GeneratedBodyEntryLinkInputV1 {
                entry: entry.identity.read(),
                signature,
                implementation: &entry.implementation,
                member_path: &entry.member_path,
                wrapper: ports.wrapper,
                helpers: ports.helpers,
                control: None,
                private_hash: private_records[private_index].as_ref(),
            });
            private_index += 1;
        }
        for declaration in factory.actual.binding_records(owner)? {
            owner.unit()?;
            declarations.push(declaration);
        }
        groups.push(group);
    }
    // Expected origins and registration contracts come from the original
    // public pre-input table, never from the declarations being validated.
    prepared.match_generated_factories_with_work_v1(requirements, &factory_inputs, owner)?;
    let mut links = reserved(factories.len(), owner)?;
    for (factory, group) in factories.iter().zip(&groups) {
        owner.unit()?;
        links.push(GeneratedBodyLinkInputV1 {
            binding: options.binding,
            profile: requirements.profile.profile,
            contract: requirements.profile.contract,
            capability,
            factory: &factory.actual.declaration,
            entries: group,
        });
    }
    let admission = GeneratedBodyAdmissionV1 {
        profile: requirements.profile,
        factories: &factory_inputs,
        definitions: requirements.definitions,
        emissions: &emissions,
        links: &links,
        wrappers: requirements.wrappers,
        helpers: requirements.helpers,
        representations: requirements.representations,
        contracts: requirements.contracts,
    };
    let request = owner.request();
    let (types, projection) = output.read();
    let assembly =
        prepare_target_types_with_work_v1(request, types, projection, options, validation, owner)?;
    let finalized = finalize_generated_target_bound_types_with_work_v1(
        &prepared,
        &assembly,
        &declarations,
        &admission,
        owner,
    )?;
    drop(assembly);
    // All borrowed tables cease to exist before their actual emitter owners.
    // No request facts are rewritten and no provisional source escapes.
    drop(links);
    drop(groups);
    drop(emissions);
    drop(private_records);
    drop(consumer_groups);
    drop(factory_inputs);
    drop(declarations);
    drop(factories);
    drop(output);
    drop(prepared);
    owner.poll()?;
    publish_target_bound_types_with_work_v1(finalized, owner)
}
