//! Synthetic H proves typed emission and actual private-engine integration, not genuine Source.
use super::*;
use crate::semantic::render::typescript::{
    family_source::*, native_members::*, native_types::*, role_text::*, tokens::Tokens,
};
mod fixture;
mod collections;

#[test]
fn hash_typed_emission_preserves_both_borrows_and_separate_early_revision() {
    fixture::run(|request, options, validation| {
        struct Continue;
        impl RenderControlProbeV1 for Continue {
            fn poll(&self) -> RenderControlStateV1 {
                RenderControlStateV1::Continue
            }
        }
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        let context = TargetBindingPreContextV1 {
            request,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: options.bound.resource_inputs,
            internal_hasher: options.bound.internal_hasher,
            validation,
            facts: options.bound.binding_input.facts,
            artifact_path: options.bound.binding_input.artifact_path,
        };
        let prepared = prepare_target_binding_plan_with_work_v1(
            options.bound.binding_input.plan,
            &context,
            &mut owner,
        )
        .unwrap();
        prepared
            .validate_generated_pre_inputs_with_work_v1(options.body, &mut owner)
            .unwrap();
        let selected = prepared.read_with_work(&mut owner).unwrap();
        let inputs = NativeMemberInputs {
            request,
            view: selected.types,
            options: context.structural,
            support: &context.resource_inputs.support_types,
            types: context.facts.types,
            scalars: context.facts.scalars,
            builtins: context.facts.builtins,
        };
        let plan = derive_hash(inputs, TypeId(17), None, &mut owner).unwrap();
        let GeneratedBodySignatureV1::TypeOperation(expected) =
            options.body.definitions[0].signature
        else {
            panic!("Hash signature")
        };
        assert_eq!(plan.signature.read(), expected);
        let NativeRecipe::Hash {
            representation_contract,
            issuer,
            ..
        } = plan.recipe
        else {
            panic!("Hash recipe")
        };
        assert_ne!(representation_contract, &issuer.contract);
        assert_eq!(issuer.target.name, "internalHasher");
        check_representations(&plan, options.body.wrappers[0], &mut owner).unwrap();
        let signature = plan.signature.read();
        let types = [
            TypeName {
                reference: &signature.parameters[0].r#type,
                local: "Receiver",
            },
            TypeName {
                reference: &signature.parameters[1].r#type,
                local: "Hasher",
            },
            TypeName {
                reference: &signature.returns,
                local: "Unit",
            },
        ];
        let ir = crate::semantic::render::typescript::representation::type_ir(
            selected.types,
            &mut owner,
        )
        .unwrap();
        let native = [NativeType {
            source: &ir[0],
            name: "Receiver",
            binding: "boolBinding",
            wrapper: "BoolWrapper",
        }];
        let families = FamilyInput {
            types: &native,
            support: &[],
            namespaces: NativeNamespaces {
                runtime: "Runtime",
                values: "Values",
                standard: "Standard",
            },
            representations_name: "Representations",
        };
        let role =
            crate::semantic::render::typescript::role_ir::type_operation_ir(signature, &mut owner)
                .unwrap();
        let names = RuntimeNames {
            context: "CallContextV1",
            call: "Call",
            cleanup: "CleanupStep",
            action: "FrameAction",
        };
        let mut tokens = Tokens::new();
        tokens.syntax("import type * as Runtime from \"@learnwy/app-core/runtime\";import * as Values from \"@learnwy/app-core/values\";type Receiver=boolean;type Hasher=Runtime.InternalHasherV1;type Unit=Values.Unit;type CallContextV1=Runtime.CallContextV1;type Call<T>=Values.Call<T>;type CleanupStep=never;type FrameAction=never;function build(binder:Runtime.GeneratedModuleBinderV1,boolBinding:{value:Runtime.ValueRepresentationV1<boolean>},scope:Runtime.LeafBodyScopeV1){const selectedHelper=",&mut owner).unwrap();
        crate::semantic::render::typescript::factory_source::hash_tokens(
            &mut tokens,
            TypeId(17),
            &families,
            &mut owner,
        )
        .unwrap();
        tokens.syntax(";if(selectedHelper.kind===\"err\")return selectedHelper;const selected=scope.use(selectedHelper.value);if(selected.kind===\"err\")return selected;const invoke=selected.value;",&mut owner).unwrap();
        for token in void_unit_tokens(
            "hashBoolBody",
            "invoke",
            "Values",
            &role,
            &types,
            &names,
            &mut owner,
        )
        .unwrap()
        {
            tokens.push(token, &mut owner).unwrap();
        }
        tokens
            .syntax("return Values.ok(hashBoolBody);}", &mut owner)
            .unwrap();
        let tokens = tokens.finish();
        let text=crate::semantic::render::typescript::text::emit_typescript_declaration_text_with_work_v1(&[crate::semantic::render::typescript::text::TypeScriptDeclarationV1 {tokens:&tokens,origin:OriginId(1)}],&mut owner).unwrap();
        let source = std::str::from_utf8(&text.bytes).unwrap();
        assert!(source.contains("invoke(c,p0,p1)"));
        assert!(source.contains("Values.UNIT"));
        assert!(source.contains("protocol.value.hashContribution()"));
        assert!(!source.contains("binder.leaf"));
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_HASH_PATH") {
            let path = std::path::PathBuf::from(destination);
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("hash-body.ts"), &text.bytes).unwrap();
        }
        // A later, consistently supplied issuer contract cannot replace the
        // separately retained early representation revision.
        let mut positions = options.body.wrappers[0].representations.to_vec();
        positions[1].revision = &issuer.contract;
        let changed = GeneratedBodyAdapterInputV1 {
            representations: &positions,
            ..options.body.wrappers[0]
        };
        let error = check_representations(&plan, changed, &mut owner)
            .err()
            .unwrap();
        assert!(matches!(
            error,
            SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                issue: ValidationIssue::Symbol,
                ..
            })
        ));
    });
}

#[test]
fn hash_typed_plan_requires_the_early_non_value_relation() {
    fixture::run(|request, options, validation| {
        struct Continue;
        impl RenderControlProbeV1 for Continue {
            fn poll(&self) -> RenderControlStateV1 {
                RenderControlStateV1::Continue
            }
        }
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        let context = TargetBindingPreContextV1 {
            request,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: options.bound.resource_inputs,
            internal_hasher: None,
            validation,
            facts: options.bound.binding_input.facts,
            artifact_path: options.bound.binding_input.artifact_path,
        };
        let prepared = prepare_target_binding_plan_with_work_v1(
            options.bound.binding_input.plan,
            &context,
            &mut owner,
        )
        .unwrap();
        let selected = prepared.read_with_work(&mut owner).unwrap();
        let inputs = NativeMemberInputs {
            request,
            view: selected.types,
            options: context.structural,
            support: &context.resource_inputs.support_types,
            types: context.facts.types,
            scalars: context.facts.scalars,
            builtins: context.facts.builtins,
        };
        let error = derive_hash(inputs, TypeId(17), None, &mut owner)
            .err()
            .unwrap();
        assert!(matches!(
            error,
            SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                issue: ValidationIssue::Symbol,
                ..
            })
        ));
    });
}

#[test]
fn real_private_hash_factory_attaches_each_collection_and_keeps_external_minor_one() {
    collections::run(|request, options, validation| {
        let output = render_typescript_generated_bound_v1(request, options, validation).unwrap();
        let file = output
            .types()
            .rendered
            .files
            .iter()
            .find(|f| f.path == "generated.ts")
            .unwrap();
        let source = std::str::from_utf8(&file.bytes).unwrap();
        assert!(source.contains("binder.privateHash<"));
        assert!(source.contains("usePrivateHash(p0.value)"));
        assert!(source.contains("invoke(c,p0,p1)"));
        let hash = output
            .body_links()
            .iter()
            .flat_map(|f| f.entries())
            .find(|e| {
                matches!(
                    e.entry(),
                    GeneratedBodyEntryV1::TypeOperation {
                        role: ValueOperationRoleV1::HashInternal,
                        ..
                    }
                )
            })
            .unwrap();
        let engine = hash.private_hash().unwrap();
        assert_eq!(engine.consumers().len(), 2);
        for consumer in engine.consumers() {
            assert_eq!(consumer.member_path(), hash.member_path());
        }
        if let Some(path) = std::env::var_os("LWY_TASK55_EMIT_REAL_HASH_PATH") {
            for file in &output.types().rendered.files {
                let path = std::path::PathBuf::from(&path).join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
        let resource = output
            .types()
            .rendered
            .files
            .iter()
            .find(|f| f.path == "lwy.target-type-resource.v1.json")
            .unwrap();
        let admission = TargetResourceAdmissionV1 {
            expected_binding: options.bound.binding.clone(),
            resource: ArtifactRefV1 {
                path: resource.path.clone(),
                kind: resource.kind,
                media_type: resource.media_type.clone(),
                bytes: resource.bytes.len() as u64,
                content: resource.content.clone(),
                origin_ids: resource.origin_ids.clone(),
            },
            limits: request.limits.clone(),
        };
        struct Files<'a>(&'a [crate::semantic::symbol::ArtifactFile]);
        impl TargetArtifactBytesV1 for Files<'_> {
            fn get(&self, path: &str) -> Option<&[u8]> {
                self.0
                    .iter()
                    .find(|f| f.path == path)
                    .map(|f| f.bytes.as_slice())
            }
        }
        let resolved = read_target_type_resource_with_internal_hasher_v1(
            &resource.bytes,
            &TargetResourceAdmissionWithInternalHasherV1 {
                base: &admission,
                internal_hasher: options.bound.internal_hasher.unwrap(),
            },
            &Files(&output.types().rendered.files),
        )
        .unwrap();
        assert_eq!(resolved.admitted_data().minor, 1);
        assert_eq!(resolved.binding(), options.bound.binding);
    });
}

#[test]
fn unused_hash_receiver_still_emits_a_real_private_cell_without_fake_consumers() {
    fixture::run(|request, options, validation| {
        let output = render_typescript_generated_bound_v1(request, options, validation).unwrap();
        let entry = output
            .body_links()
            .iter()
            .flat_map(|f| f.entries())
            .next()
            .unwrap();
        assert!(entry.private_hash().unwrap().consumers().is_empty());
        let file = output
            .types()
            .rendered
            .files
            .iter()
            .find(|f| f.path == "generated.ts")
            .unwrap();
        assert!(
            std::str::from_utf8(&file.bytes)
                .unwrap()
                .contains("binder.privateHash<")
        );
    });
}

#[test]
fn private_hash_final_join_rejects_consistently_forged_emission_and_link_records() {
    forged_records(0..10);
}

#[test]
fn private_hash_attachment_rejects_another_collections_statement() {
    forged_records(10..11);
}

#[test]
fn private_hash_attachment_rejects_the_whole_factory_span() {
    forged_records(11..12);
}

#[test]
fn private_hash_attachment_rejects_a_same_signature_replacement_cell_operand() {
    forged_records(12..13);
}

fn forged_records(mutations: std::ops::Range<u8>) {
    for mutation in mutations {
        collections::run(|request, options, validation| {
            struct Continue;
            impl RenderControlProbeV1 for Continue {
                fn poll(&self) -> RenderControlStateV1 {
                    RenderControlStateV1::Continue
                }
            }
            let control = SourceRenderControlV1 {
                probe: &Continue,
                max_work_between_polls: 1,
            };
            let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
            let context = TargetBindingPreContextV1 {
                request,
                structural: options.bound.structural,
                binding: options.bound.binding,
                resource_inputs: options.bound.resource_inputs,
                internal_hasher: options.bound.internal_hasher,
                validation,
                facts: options.bound.binding_input.facts,
                artifact_path: options.bound.binding_input.artifact_path,
            };
            let prepared = crate::semantic::render::typescript::attempt::prepare_generated_binding(
                &context,
                options.bound.binding_input.plan,
                options.body,
                &mut owner,
            )
            .unwrap();
            let mut emitted = crate::semantic::render::typescript::package::generated(
                &prepared,
                &context,
                options.body,
                &mut owner,
            )
            .unwrap();
            let ordinary_span = emitted
                .factories
                .iter()
                .flat_map(|f| &f.actual.entries)
                .find(|e| {
                    !matches!(
                        e.identity.read(),
                        GeneratedBodyEntryV1::TypeOperation {
                            role: ValueOperationRoleV1::HashInternal,
                            ..
                        }
                    )
                })
                .unwrap()
                .compiler_span
                .clone();
            let factory_span = emitted.factories[0].actual.declaration.span.clone();
            let entry = emitted
                .factories
                .iter_mut()
                .flat_map(|f| &mut f.actual.entries)
                .find(|e| {
                    matches!(
                        e.identity.read(),
                        GeneratedBodyEntryV1::TypeOperation {
                            role: ValueOperationRoleV1::HashInternal,
                            ..
                        }
                    )
                })
                .unwrap();
            if mutation == 0 {
                entry.private_hash = None;
            } else {
                let hash = entry.private_hash.as_mut().unwrap();
                match mutation {
                    1 => hash.consumers.clear(),
                    2 => {
                        let consumer = &hash.consumers[0];
                        let duplicate=crate::semantic::render::typescript::factory_source::ActualPrivateHashConsumer {collection:consumer.collection,kind:consumer.kind,attachment:consumer.attachment,span:consumer.span.clone()};
                        hash.consumers.push(duplicate);
                    }
                    3 => hash.consumers[0].kind = GeneratedPrivateHashConsumerKindV1::SetElement,
                    4 => hash.consumers[0].collection = TypeId(17),
                    5 => hash.consumers[0].attachment = hash.registration.binding,
                    6 => hash.registration = hash.contribution,
                    7 => entry.member_path[0] = "otherHash".into(),
                    8 => hash.registration_span = ordinary_span,
                    9 => {}
                    10 => hash.consumers[0].span = hash.consumers[1].span.clone(),
                    11 => hash.consumers[0].span = factory_span,
                    12 => {}
                    _ => unreachable!(),
                }
            }
            if mutation == 9 {
                let hash = entry.private_hash.as_ref().unwrap();
                let attachment = hash.consumers[0].attachment;
                let (types, projection) = emitted.output.read();
                let mut projection = projection.clone();
                let target = &types
                    .api
                    .operations
                    .iter()
                    .find(|op| op.role == ValueOperationRoleV1::HashInternal)
                    .unwrap()
                    .target;
                let binding = projection
                    .symbol_bindings
                    .iter_mut()
                    .find(|binding| &binding.target == target)
                    .unwrap();
                let before = binding.helpers.len();
                binding.helpers.retain(|key| {
                    key.contract_id != attachment.requirement.contract_id
                        || key.symbol != attachment.symbol_id
                });
                assert!(binding.helpers.len() < before);
                emitted.output =
                    crate::semantic::render::typescript::output_owner::OutputOwner::retain(
                        types,
                        &projection,
                        &mut owner,
                    )
                    .unwrap();
            }
            if mutation == 12 {
                replacement_cell(&mut emitted.output, &mut emitted.factories, &mut owner);
            }
            let assembly = TargetTypeAssemblyOptionsV1 {
                structural: context.structural,
                binding: context.binding,
                resource_inputs: context.resource_inputs,
                internal_hasher: context.internal_hasher,
            };
            let error = crate::semantic::render::typescript::generated_completion::finish(
                prepared,
                emitted.output,
                emitted.factories,
                options.body,
                &assembly,
                validation,
                &mut owner,
            )
            .err()
            .unwrap();
            assert!(
                matches!(error, SourceTypeRenderErrorV1::Rejected(_)),
                "mutation {mutation}"
            );
        });
    }
}

fn replacement_cell(
    output: &mut crate::semantic::render::typescript::output_owner::OutputOwner,
    factories: &mut [crate::semantic::render::typescript::generated_completion::FactoryEmission<
        '_,
    >],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) {
    // The copied object keeps the same compiler/signature but is a different cell.
    // Refresh all artifact metadata so rejection must come from the typed call join.
    let factory = &mut factories[0].actual;
    let selected = factory
        .entries
        .iter()
        .find_map(|e| e.private_hash.as_ref())
        .unwrap();
    let call = selected.consumers.last().unwrap().span.clone();
    let slice = &factory.file.bytes[call.start as usize..call.end as usize];
    let relative = slice
        .windows(b"p0.value".len())
        .position(|w| w == b"p0.value")
        .unwrap();
    let at = call.start as usize + relative;
    factory
        .file
        .bytes
        .splice(at..at + b"p0.value".len(), b"{...p0.value}".iter().copied());
    let delta = b"{...p0.value}".len() - b"p0.value".len();
    let shift = |range: &mut crate::semantic::request::ByteRange| {
        if range.start >= at as u64 {
            range.start += delta as u64;
        }
        if range.end > at as u64 {
            range.end += delta as u64;
        }
    };
    shift(&mut factory.declaration.span);
    for entry in &mut factory.entries {
        shift(&mut entry.compiler_span);
        shift(&mut entry.implementation.span);
        if let Some(hash) = &mut entry.private_hash {
            shift(&mut hash.registration_span);
            for consumer in &mut hash.consumers {
                shift(&mut consumer.span);
            }
        }
    }
    for call in &mut factory.private_hash_calls {
        shift(call.span_mut());
    }
    factory.file.content = owner.digest(&factory.file.bytes).unwrap();
    for mapping in &mut factory.mappings {
        shift(&mut mapping.generated);
        mapping.artifact_content = factory.file.content.clone();
    }
    let (types, projection) = output.read();
    let mut types = types.clone();
    let mut projection = projection.clone();
    let file = types
        .rendered
        .files
        .iter_mut()
        .find(|f| f.path == factory.file.path)
        .unwrap();
    file.bytes = factory.file.bytes.clone();
    file.content = factory.file.content.clone();
    for mapping in &mut types.rendered.origins.mappings {
        if mapping.artifact == file.path {
            shift(&mut mapping.generated);
            mapping.artifact_content = file.content.clone();
        }
    }
    for binding in &mut projection.symbol_bindings {
        if binding.target.artifact == file.path {
            let mut range = crate::semantic::request::ByteRange {
                start: binding.declaration_start,
                end: binding.declaration_end,
            };
            shift(&mut range);
            binding.declaration_start = range.start;
            binding.declaration_end = range.end;
        }
    }
    *output = crate::semantic::render::typescript::output_owner::OutputOwner::retain(
        &types,
        &projection,
        owner,
    )
    .unwrap();
}
