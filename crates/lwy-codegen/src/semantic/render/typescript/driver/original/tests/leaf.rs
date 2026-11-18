//! H projection metadata and actual APP body ports; no private Source issuance.
use super::*;

pub(super) fn leaf_fixture(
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
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![Derive {
                protocol: "Eq".into(),
                codec_profile: None,
            }],
        });
        request.graph.roots.push(TypeId(17));
        let mut scalar = frame();
        scalar.kind = DeclarationKind::BuiltinType;
        scalar.declaration_path = vec!["Bool".into()];
        let logical = DeclType::Named {
            symbol: scalar.clone(),
            args: vec![],
        };
        let reference = TargetTypeRefV1::Graph(TypeId(17));
        let signature = ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            convention: TargetConventionV1::Leaf,
            parameters: vec![
                TargetParameterV1 {
                    r#type: reference.clone(),
                    ownership: Ownership::Borrow
                };
                2
            ],
            returns: reference.clone(),
            return_ownership: ReturnOwnership::Value,
        };
        let declaration = DeclSignature {
            parameters: vec![
                ParameterDecl {
                    name: "left".into(),
                    ty: logical.clone(),
                    ownership: Ownership::Borrow,
                },
                ParameterDecl {
                    name: "right".into(),
                    ty: logical.clone(),
                    ownership: Ownership::Borrow,
                },
            ],
            returns: logical.clone(),
            ..super::signature()
        };
        let runtime = options
            .bound
            .structural
            .package
            .dependencies
            .iter()
            .find(|package| package.public_entry == "@learnwy/app-core/runtime")
            .unwrap();
        let mut adapter = |id: &str, owner: &str, member: &str| {
            let contract = HelperContract {
                id: id.into(),
                revision: revision(id),
                public_entry: runtime.public_entry.clone(),
                symbols: vec![HelperSymbol {
                    id: id.into(),
                    signature: declaration.clone(),
                    abi: None,
                }],
                algorithm_revision: revision("algorithm"),
                data_revisions: vec![],
                catalogue_leaves: vec!["synthetic/bool-equality".into()],
                transitive: vec![],
            };
            let binding = TargetHelperBindingV1 {
                requirement: HelperRequirement {
                    contract_id: id.into(),
                    revision: contract.revision.clone(),
                    symbols: vec![id.into()],
                },
                symbol_id: id.into(),
                declaration: declaration.clone(),
                target: TargetSymbol {
                    package: runtime.clone(),
                    module: vec![owner.into()],
                    name: member.into(),
                    kind: TargetSymbolKindV1::Function,
                },
                abi: BoundaryAbi::LanguageModule {
                    contract: revision("adapter"),
                },
                convention: TargetConventionV1::Leaf,
                contract: revision("adapter"),
            };
            request.helper_contracts.push(contract);
            binding
        };
        let wrapper_binding = adapter("bool-wrapper", "GeneratedModuleBinderV1", "leaf");
        let helper_binding = adapter("bool-equality", "ValueProtocolBindingsV1", "equal");
        let representation_binding =
            adapter("bool-representation", "GeneratedModuleBinderV1", "boolean");
        drop(adapter);
        request.helper_contracts.sort_by(|a, b| a.id.cmp(&b.id));
        let representations = [
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[0]),
                revision: &representation_binding.contract,
                binding: &representation_binding,
            },
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeReturn {
                    r#type: &signature.returns,
                    ownership: signature.return_ownership,
                },
                revision: &representation_binding.contract,
                binding: &representation_binding,
            },
        ];
        let positions = [representations[0], representations[0], representations[1]];
        let wrapper = GeneratedBodyAdapterInputV1 {
            binding: &wrapper_binding,
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &positions,
        };
        let helper = GeneratedBodyAdapterInputV1 {
            binding: &helper_binding,
            ..wrapper
        };
        let wrappers = [wrapper];
        let helpers = [helper];
        let types = [BindingTypeInputV1 {
            source: &logical,
            target: &reference,
        }];
        let scalars = [BindingScalarInputV1 {
            kind: ScalarKind::Bool,
            declaration: &scalar,
        }];
        let facts = TargetBindingPreInputsV1 {
            types: &types,
            scalars: &scalars,
            helpers: &request.helper_contracts,
            ..*options.bound.binding_input.facts
        };
        let inputs = TargetResourceInputsV1 {
            declarations: vec![DeclarationBindingV1 {
                symbol: scalar.clone(),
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
            resource_inputs: &inputs,
            binding_input: TargetBindingRenderInputV1 {
                facts: &facts,
                plan: options.bound.binding_input.plan,
                artifact_path: options.bound.binding_input.artifact_path,
            },
            structural: options.bound.structural,
            binding: options.bound.binding,
        };
        let factory = options.body.factories[0].export;
        let implementation = TargetSymbol {
            name: "equalBoolBody".into(),
            ..factory.clone()
        };
        let member = vec!["equalBool".into(), "compiler".into()];
        let definitions = [GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: TypeId(17),
                role: ValueOperationRoleV1::Equal,
                member: None,
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            factory,
            implementation: &implementation,
            member_path: &member,
            wrapper,
            helpers: &helpers,
            control: None,
            origin: OriginId(1),
        }];
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &helpers,
            representations: &representations,
            contracts: &request.helper_contracts,
            ..*options.body
        };
        let generated = TargetGeneratedBoundRenderOptionsV1 {
            bound: &bound,
            body: &body,
        };
        run(&request, &generated, validation);
    });
}

#[test]
fn public_leaf_package_indexes_the_actual_registered_equality_and_body_span() {
    leaf_fixture(|request, options, validation| {
        let result = render_typescript_generated_bound_v1(request, options, validation).unwrap();
        let operation = result
            .types()
            .api
            .operations
            .iter()
            .find(|operation| operation.role == ValueOperationRoleV1::Equal)
            .expect("requested equality survives public publication");
        assert_eq!(
            operation.signature.parameters[0].r#type,
            TargetTypeRefV1::Graph(TypeId(17))
        );
        assert_eq!(operation.target.name, "equalBool");
        let source = &result
            .types()
            .rendered
            .files
            .iter()
            .find(|file| file.path == operation.target.artifact)
            .unwrap()
            .bytes;
        let entry = &result.body_links()[0].entries()[0];
        let span = &entry.implementation().span;
        let body = std::str::from_utf8(&source[span.start as usize..span.end as usize]).unwrap();
        assert!(body.starts_with("function equalBoolBody("));
        assert!(body.contains("return invoke("));
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_LEAF_PATH") {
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
fn public_equality_cannot_lose_an_argument_from_both_expected_and_observed_tables() {
    leaf_fixture(|request, options, validation| {
        let GeneratedBodySignatureV1::TypeOperation(original) =
            options.body.definitions[0].signature
        else {
            panic!("type operation");
        };
        let mut wrong = original.clone();
        wrong.parameters.pop();
        let positions = [
            options.body.representations[0],
            options.body.representations[1],
        ];
        let wrapper = GeneratedBodyAdapterInputV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&wrong),
            representations: &positions,
            ..options.body.wrappers[0]
        };
        let helper = GeneratedBodyAdapterInputV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&wrong),
            representations: &positions,
            ..options.body.helpers[0]
        };
        let wrappers = [wrapper];
        let helpers = [helper];
        let definitions = [GeneratedBodyDefinitionV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&wrong),
            wrapper,
            helpers: &helpers,
            ..options.body.definitions[0]
        }];
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &helpers,
            ..*options.body
        };
        let options = TargetGeneratedBoundRenderOptionsV1 {
            bound: options.bound,
            body: &body,
        };
        assert!(matches!(
            render_typescript_generated_bound_v1(request, &options, validation),
            Err(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            })
        ));
    });
}
