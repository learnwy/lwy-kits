//! H metadata drives genuine canonical Unit construction, without a forged helper.
use super::*;

pub(super) fn unit_fixture(
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    fixture(|base, options, validation| {
        let mut request = base.clone();
        request.graph.nodes.push(TypeNode {
            id: TypeId(17),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Scalar(ScalarKind::Unit),
        });
        request.graph.roots.push(TypeId(17));
        let mut unit = frame();
        unit.kind = DeclarationKind::BuiltinType;
        unit.declaration_path = vec!["Unit".into()];
        let logical = DeclType::Named {
            symbol: unit.clone(),
            args: vec![],
        };
        let declaration = DeclSignature {
            returns: logical.clone(),
            ..signature()
        };
        let target = TargetTypeRefV1::Graph(TypeId(17));
        let signature = ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            parameters: vec![],
            returns: target.clone(),
            return_ownership: ReturnOwnership::Value,
            convention: TargetConventionV1::Leaf,
        };
        let runtime = &options.bound.structural.package.dependencies[0];
        let mut adapter = |id: &str, member: &str| {
            let revision = revision(id);
            request.helper_contracts.push(HelperContract {
                id: id.into(),
                revision: revision.clone(),
                public_entry: runtime.public_entry.clone(),
                symbols: vec![HelperSymbol {
                    id: id.into(),
                    signature: declaration.clone(),
                    abi: None,
                }],
                algorithm_revision: revision.clone(),
                data_revisions: vec![],
                catalogue_leaves: vec!["synthetic/unit".into()],
                transitive: vec![],
            });
            TargetHelperBindingV1 {
                requirement: HelperRequirement {
                    contract_id: id.into(),
                    revision: revision.clone(),
                    symbols: vec![id.into()],
                },
                symbol_id: id.into(),
                declaration: declaration.clone(),
                target: TargetSymbol {
                    package: runtime.clone(),
                    module: vec!["GeneratedModuleBinderV1".into()],
                    name: member.into(),
                    kind: TargetSymbolKindV1::Function,
                },
                abi: BoundaryAbi::LanguageModule {
                    contract: revision.clone(),
                },
                convention: TargetConventionV1::Leaf,
                contract: revision,
            }
        };
        let wrapper_binding = adapter("unit-wrapper", "leaf");
        let representation_binding = adapter("unit-representation", "unit");
        drop(adapter);
        request.helper_contracts.sort_by(|a, b| a.id.cmp(&b.id));
        let representations = [GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeReturn {
                r#type: &signature.returns,
                ownership: signature.return_ownership,
            },
            revision: &representation_binding.contract,
            binding: &representation_binding,
        }];
        let wrapper = GeneratedBodyAdapterInputV1 {
            binding: &wrapper_binding,
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &representations,
        };
        let wrappers = [wrapper];
        let types = [BindingTypeInputV1 {
            source: &logical,
            target: &target,
        }];
        let scalars = [BindingScalarInputV1 {
            kind: ScalarKind::Unit,
            declaration: &unit,
        }];
        let facts = TargetBindingPreInputsV1 {
            types: &types,
            scalars: &scalars,
            helpers: &request.helper_contracts,
            ..*options.bound.binding_input.facts
        };
        let inputs = TargetResourceInputsV1 {
            declarations: vec![DeclarationBindingV1 {
                symbol: unit.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            }],
            support_types: vec![],
        };
        let bound = TargetBoundRenderOptionsV1 {
            internal_hasher: None,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: &inputs,
            binding_input: TargetBindingRenderInputV1 {
                plan: options.bound.binding_input.plan,
                facts: &facts,
                artifact_path: options.bound.binding_input.artifact_path,
            },
        };
        let factory = options.body.factories[0].export;
        let implementation = TargetSymbol {
            name: "makeUnitBody".into(),
            ..factory.clone()
        };
        let path = vec!["makeUnit".into(), "compiler".into()];
        let definitions = [GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: TypeId(17),
                role: ValueOperationRoleV1::Make,
                member: None,
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            factory,
            implementation: &implementation,
            member_path: &path,
            wrapper,
            helpers: &[],
            control: None,
            origin: OriginId(1),
        }];
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &[],
            representations: &representations,
            contracts: &request.helper_contracts,
            ..*options.body
        };
        run(
            &request,
            &TargetGeneratedBoundRenderOptionsV1 {
                bound: &bound,
                body: &body,
            },
            validation,
        );
    });
}

#[test]
fn public_unit_constructor_returns_actual_canonical_body_and_empty_argument_abi() {
    unit_fixture(|request, options, validation| {
        let result = render_typescript_generated_bound_v1(request, options, validation).unwrap();
        let operation = result
            .types()
            .api
            .operations
            .iter()
            .find(|operation| operation.role == ValueOperationRoleV1::Make)
            .unwrap();
        assert!(operation.signature.parameters.is_empty());
        assert_eq!(
            operation.signature.returns,
            TargetTypeRefV1::Graph(TypeId(17))
        );
        let body = result.body_links()[0].entries()[0].implementation();
        assert!(
            result
                .types()
                .rendered
                .origins
                .mappings
                .iter()
                .any(|mapping| {
                    mapping.artifact == body.emitted.artifact
                        && mapping.generated == body.span
                        && mapping.origins.contains(&OriginId(1))
                })
        );
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_UNIT_PATH") {
            let destination = std::path::PathBuf::from(destination);
            for file in &result.types().rendered.files {
                let path = destination.join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}

#[test]
fn unit_constructor_cannot_gain_a_parameter_in_both_expected_tables() {
    unit_fixture(|request, options, validation| {
        let GeneratedBodySignatureV1::TypeOperation(original) =
            options.body.definitions[0].signature
        else {
            panic!("unit fixture");
        };
        let mut signature = original.clone();
        signature.parameters.push(TargetParameterV1 {
            r#type: original.returns.clone(),
            ownership: Ownership::Borrow,
        });
        let parameter = GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[0]),
            ..options.body.representations[0]
        };
        let representations = [parameter, options.body.representations[0]];
        let wrapper = GeneratedBodyAdapterInputV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &representations,
            ..options.body.wrappers[0]
        };
        let wrappers = [wrapper];
        let definitions = [GeneratedBodyDefinitionV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            wrapper,
            ..options.body.definitions[0]
        }];
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &wrappers,
            representations: &representations,
            ..*options.body
        };
        let result = render_typescript_generated_bound_v1(
            request,
            &TargetGeneratedBoundRenderOptionsV1 {
                bound: options.bound,
                body: &body,
            },
            validation,
        );
        assert!(matches!(
            result,
            Err(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            })
        ));
    });
}

#[test]
fn controlled_unit_package_keeps_original_work_and_sticky_output_invalidation() {
    unit_fixture(|request, options, validation| {
        let probe = Stop(Cell::new(RenderControlStateV1::Continue));
        let source = SourceTargetRenderOptionsV1 {
            internal_hasher: options.bound.internal_hasher,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: options.bound.resource_inputs,
            control: SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
        };
        let bound = SourceTargetBoundRenderOptionsV1 {
            source: &source,
            binding_input: TargetBindingRenderInputV1 {
                plan: options.bound.binding_input.plan,
                facts: options.bound.binding_input.facts,
                artifact_path: options.bound.binding_input.artifact_path,
            },
        };
        let generated = SourceTargetGeneratedBoundRenderOptionsV1 {
            bound: &bound,
            body: options.body,
        };
        let mut owner = SourceTargetWorkV1::new(request, &source.control, None).unwrap();
        owner.unit().unwrap();
        let spent = owner.performed();
        let output = render_typescript_source_types_generated_bound_with_work_v1(
            request, &generated, validation, &mut owner,
        )
        .unwrap();
        assert!(owner.performed() > spent);
        drop(owner);
        let emitted = output.read(&source.control).unwrap();
        assert!(
            emitted
                .types()
                .api
                .operations
                .iter()
                .any(|operation| operation.type_id == TypeId(17)
                    && operation.role == ValueOperationRoleV1::Make
                    && operation.signature.parameters.is_empty())
        );
        let implementation = emitted.body_links()[0].entries()[0].implementation();
        assert!(implementation.span.start < implementation.span.end);
        // Compare actual controlled-route output to the retained, executed Unit
        // packet. No handwritten implementation or replacement Source issuer.
        if let Some(directory) = std::env::var_os("LWY_TASK55_COMPARE_UNIT_PATH") {
            let directory = std::path::PathBuf::from(directory);
            for file in &emitted.types().rendered.files {
                assert_eq!(
                    std::fs::read(directory.join(&file.path)).unwrap(),
                    file.bytes
                );
            }
        }
        probe.0.set(RenderControlStateV1::Invalidated);
        assert!(matches!(
            output.read(&source.control),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
        probe.0.set(RenderControlStateV1::Continue);
        assert!(matches!(
            output.read(&source.control),
            Err(SourceTypeRenderErrorV1::Invalidated)
        ));
    });
}
