//! Executable S6–S8 joins independent requirements with retained emission facts.
use super::factory_source::{ActualFactory, ActualFactorySignature};
use super::super::output_owner::OutputOwner;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_binding_plan::*, target_resource::*,
    target_types::*, validate::*,
};

pub(in crate::semantic::render::typescript) struct FactoryEmission<'a> {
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

fn signature(actual: ActualFactorySignature<'_>) -> GeneratedBodySignatureV1<'_> {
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

/// Bind emitter-measured function spans to the exact finally admitted artifact bytes.
fn validate_codec_functions(
    spans: &[CodecProgramFunctionSpanV1],
    assembly: &PreparedTargetTypesV1,
    finalized: &FinalizedTargetBoundTypesV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if spans.is_empty() {
        return Ok(());
    }
    let original = assembly.read_with_work(owner)?;
    let actual = finalized.read_with_work(assembly, owner)?;
    let mut before = None;
    for file in &original.types.rendered.files {
        owner.unit()?;
        if owner
            .compare_bytes(file.path.as_bytes(), b"lwy-codecs.ts")?
            .is_eq()
            && before.replace(file).is_some()
        {
            return owner.reject(mismatch());
        }
    }
    let mut after = None;
    for file in &actual.types().rendered.files {
        owner.unit()?;
        if owner
            .compare_bytes(file.path.as_bytes(), b"lwy-codecs.ts")?
            .is_eq()
            && after.replace(file).is_some()
        {
            return owner.reject(mismatch());
        }
    }
    let (Some(before), Some(after)) = (before, after) else {
        return owner.reject(mismatch());
    };
    if !owner.compare_bytes(&before.bytes, &after.bytes)?.is_eq() {
        return owner.reject(mismatch());
    }
    let roles = [
        CodecProgramFunctionRoleV1::Run,
        CodecProgramFunctionRoleV1::Value,
        CodecProgramFunctionRoleV1::Encode,
        CodecProgramFunctionRoleV1::Decode,
        CodecProgramFunctionRoleV1::ToJson,
        CodecProgramFunctionRoleV1::FromJson,
        CodecProgramFunctionRoleV1::Schema,
        CodecProgramFunctionRoleV1::Identity,
    ];
    if spans.len() % roles.len() != 0 {
        return owner.reject(mismatch());
    }
    let mut previous_end = 0u64;
    for group in spans.chunks(roles.len()) {
        let index = group[0].request_index;
        if owner.request().codecs.get(index as usize).is_none() {
            return owner.reject(mismatch());
        }
        for (span, role) in group.iter().zip(roles) {
            owner.unit()?;
            let mut origin_found = false;
            for origin in &after.origin_ids {
                owner.unit()?;
                origin_found |= *origin == span.origin;
            }
            if span.request_index != index
                || span.role != role
                || span.export.is_empty()
                || !origin_found
                || span.start < previous_end
                || span.start >= span.end
                || span.end > after.bytes.len() as u64
            {
                return owner.reject(mismatch());
            }
            previous_end = span.end;
        }
    }
    owner.poll()
}

/// Own all provisional emitted factories through final admission, and dispose
/// them before the final publication poll. The returned output has no body proof
/// until the shared complete-set finalizer has accepted these actual records.
pub(in crate::semantic::render::typescript) fn finish<'a>(
    prepared: PreparedTargetBindingV1<'a>,
    output: OutputOwner,
    factories: Vec<FactoryEmission<'a>>,
    requirements: &GeneratedBodyPreInputsV1<'a>,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBoundTypesV1, SourceTypeRenderErrorV1> {
    finish_with_expectation(
        prepared,
        output,
        factories,
        vec![],
        requirements,
        options,
        validation,
        owner,
        |_, _, _, _, _| Ok::<(), SourceTypeRenderErrorV1>(()),
    )
    .map(|(output, ())| output)
    .map_err(|error| match error {
        SourceExpectationErrorV1::Target(error) | SourceExpectationErrorV1::Expectation(error) => {
            error
        }
    })
}

/// Compose independently owned expectation data before provisional owners are retired.
#[expect(
    clippy::too_many_arguments,
    reason = "The callback borrows the original preparation, assembly and finalized attempt"
)]
pub(in crate::semantic::render::typescript) fn finish_with_expectation<'a, T, E>(
    prepared: PreparedTargetBindingV1<'a>,
    output: OutputOwner,
    factories: Vec<FactoryEmission<'a>>,
    codec_functions: Vec<CodecProgramFunctionSpanV1>,
    requirements: &GeneratedBodyPreInputsV1<'a>,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
    compose: impl FnOnce(
        &PreparedTargetBindingV1<'_>,
        &PreparedTargetTypesV1,
        &FinalizedTargetBoundTypesV1,
        &[CodecProgramFunctionSpanV1],
        &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<T, E>,
) -> Result<(TargetBoundTypesV1, T), SourceExpectationErrorV1<E>> {
    owner.poll()?;
    if requirements.profile.mode != GeneratedBodyProfileModeV1::ExecutableFactory {
        return owner.reject(mismatch()).map_err(Into::into);
    }
    let Some(capability) = requirements.profile.factory_link else {
        return owner.reject(mismatch()).map_err(Into::into);
    };
    let mut count = 0usize;
    for factory in &factories {
        owner.unit()?;
        let Some(next) = count.checked_add(factory.actual.entries.len()) else {
            return owner.reject(limit()).map_err(Into::into);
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
            let ports = entry.adapters.direct()?;
            let signature = signature(factory.actual.signature(entry));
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
    validate_codec_functions(&codec_functions, &assembly, &finalized, owner)?;
    let expected = compose(&prepared, &assembly, &finalized, &codec_functions, owner)
        .map_err(SourceExpectationErrorV1::Expectation)?;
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
    drop(codec_functions);
    drop(output);
    drop(prepared);
    owner.poll()?;
    let output = publish_target_bound_types_with_work_v1(finalized, owner)?;
    Ok((output, expected))
}
