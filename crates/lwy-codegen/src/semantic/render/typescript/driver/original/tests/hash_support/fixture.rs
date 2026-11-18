//! Explicit H composition uses the accepted shared admission and real public ports.
use super::*;

pub(super) fn run(
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    super::super::fixture(|base, options, validation| {
        let mut request = base.clone();
        request.limits.steps = 100_000_000;
        request.graph.nodes.push(TypeNode {
            id: TypeId(17),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![Derive {
                protocol: "Hash".into(),
                codec_profile: None,
            }],
        });
        request.graph.roots.push(TypeId(17));
        let symbol = |name: &str| {
            let mut s = frame();
            s.kind = DeclarationKind::BuiltinType;
            s.declaration_path = vec![name.into()];
            s
        };
        let boolean = symbol("HBool");
        let unit = symbol("HUnit");
        let hasher = symbol("HInternalHasher");
        let argument = symbol("HHostArgument");
        let named = |s: &RenderSymbolId| DeclType::Named {
            symbol: s.clone(),
            args: vec![],
        };
        let logical = [named(&boolean), named(&unit), named(&hasher)];
        let unit_ref = TargetTypeRefV1::Library {
            declaration: unit.clone(),
            arguments: vec![],
        };
        let hasher_ref = TargetTypeRefV1::Library {
            declaration: hasher.clone(),
            arguments: vec![],
        };
        let source = DeclSignature {
            parameters: vec![
                ParameterDecl {
                    name: "value".into(),
                    ty: logical[0].clone(),
                    ownership: Ownership::Borrow,
                },
                ParameterDecl {
                    name: "hasher".into(),
                    ty: logical[2].clone(),
                    ownership: Ownership::Borrow,
                },
            ],
            returns: logical[1].clone(),
            ..signature()
        };
        let mut structural = options.bound.structural.clone();
        for package in &mut structural.package.dependencies {
            package.content =
                Digest("3bce35a2fc405fd492d1c71cc3c6a39e7e69a259b5d6458a39378f097f47f4bf".into());
        }
        let runtime = structural
            .package
            .dependencies
            .iter()
            .find(|p| p.public_entry == "@learnwy/app-core/runtime")
            .unwrap()
            .clone();
        let issuer_source = DeclSignature {
            parameters: vec![],
            returns: DeclType::Named {
                symbol: argument.clone(),
                args: vec![DeclArgument::Type(logical[2].clone())],
            },
            ..signature()
        };
        let mut port = |id: &str, class: &str, name: &str, declaration: &DeclSignature| {
            let contract = HelperContract {
                id: id.into(),
                revision: revision(id),
                public_entry: runtime.public_entry.clone(),
                symbols: vec![HelperSymbol {
                    id: id.into(),
                    signature: declaration.clone(),
                    abi: None,
                }],
                algorithm_revision: revision("H-algorithm"),
                data_revisions: vec![],
                catalogue_leaves: vec!["synthetic/hash".into()],
                transitive: vec![],
            };
            request.helper_contracts.push(contract.clone());
            TargetHelperBindingV1 {
                requirement: HelperRequirement {
                    contract_id: id.into(),
                    revision: contract.revision,
                    symbols: vec![id.into()],
                },
                symbol_id: id.into(),
                declaration: declaration.clone(),
                target: TargetSymbol {
                    package: runtime.clone(),
                    module: vec![class.into()],
                    name: name.into(),
                    kind: TargetSymbolKindV1::Function,
                },
                abi: BoundaryAbi::LanguageModule {
                    contract: revision("H-adapter"),
                },
                convention: TargetConventionV1::Leaf,
                contract: revision("H-adapter"),
            }
        };
        let bindings = vec![
            port(
                "H-wrapper",
                "GeneratedModuleBinderV1",
                "privateHash",
                &source,
            ),
            port(
                "H-hash",
                "ValueProtocolBindingsV1",
                "hashContribution",
                &source,
            ),
            port(
                "H-issuer",
                "GeneratedModuleBinderV1",
                "internalHasher",
                &issuer_source,
            ),
            port("H-bool", "GeneratedModuleBinderV1", "boolean", &source),
            port("H-unit", "GeneratedModuleBinderV1", "unit", &source),
        ];
        drop(port);
        request.helper_contracts.sort_by(|a, b| a.id.cmp(&b.id));
        structural.bindings = bindings.clone();
        let declaration = |s: &RenderSymbolId| DeclarationBindingV1 {
            symbol: s.clone(),
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        };
        let approved_declaration = declaration(&hasher);
        let mut argument_declaration = declaration(&argument);
        let DeclarationBodyV1::Type {
            type_parameters, ..
        } = &mut argument_declaration.body
        else {
            unreachable!()
        };
        type_parameters.push(TypeParameterDecl {
            name: "T".into(),
            bounds: vec![],
        });
        let mut callable = symbol("HHashCallable");
        callable.kind = DeclarationKind::Function;
        let mut inputs = TargetResourceInputsV1 {
            declarations: vec![
                declaration(&boolean),
                declaration(&unit),
                approved_declaration.clone(),
                argument_declaration,
                DeclarationBindingV1 {
                    symbol: callable,
                    origin: OriginId(1),
                    body: DeclarationBodyV1::Callable {
                        signature: source.clone(),
                    },
                },
            ],
            support_types: vec![SupportTypeDefinitionV1 {
                reference: unit_ref.clone(),
                origin: OriginId(1),
                derives: vec![],
                shape: SupportTypeShapeV1::Scalar(ScalarKind::Unit),
            }],
        };
        let mut issuer_declaration = symbol("HInternalHasherIssuer");
        issuer_declaration.kind = DeclarationKind::Function;
        inputs.declarations.push(DeclarationBindingV1 {
            symbol: issuer_declaration,
            origin: OriginId(1),
            body: DeclarationBodyV1::Callable {
                signature: issuer_source.clone(),
            },
        });
        let key = HelperKeyV1 {
            contract_id: bindings[2].requirement.contract_id.clone(),
            revision: bindings[2].requirement.revision.clone(),
            symbol: bindings[2].symbol_id.clone(),
        };
        // This explicit H approval is independent of all later candidate representation tables.
        let representation_contract = revision("H-borrow-only-representation");
        let selected = [InternalHasherSupportSelectionV1 {
            declaration: &hasher,
            origin: OriginId(1),
            argument_issuer: &key,
            representation_contract: &representation_contract,
        }];
        let approved = [InternalHasherRepresentationApprovalV1 {
            declaration: &approved_declaration,
            argument_issuer: &bindings[2],
            representation_contract: &representation_contract,
        }];
        let admission = InternalHasherAdmissionContextV1 {
            binding: options.bound.binding,
            profile: &structural.package.profile,
            approved: &approved,
        };
        let loan = InternalHasherSupportInputsV1 {
            selected: &selected,
            admission: &admission,
        };
        let bool_ref = TargetTypeRefV1::Graph(TypeId(17));
        let source_types = [
            BindingTypeInputV1 {
                source: &logical[0],
                target: &bool_ref,
            },
            BindingTypeInputV1 {
                source: &logical[1],
                target: &unit_ref,
            },
        ];
        let scalars = [
            BindingScalarInputV1 {
                declaration: &boolean,
                kind: ScalarKind::Bool,
            },
            BindingScalarInputV1 {
                declaration: &unit,
                kind: ScalarKind::Unit,
            },
        ];
        let facts = TargetBindingPreInputsV1 {
            package: &structural.package,
            types: &source_types,
            scalars: &scalars,
            helpers: &request.helper_contracts,
            ..*options.bound.binding_input.facts
        };
        let bound = TargetBoundRenderOptionsV1 {
            internal_hasher: Some(&loan),
            structural: &structural,
            resource_inputs: &inputs,
            binding_input: TargetBindingRenderInputV1 {
                facts: &facts,
                ..options.bound.binding_input
            },
            ..*options.bound
        };
        let signature = ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            parameters: vec![
                TargetParameterV1 {
                    r#type: bool_ref.clone(),
                    ownership: Ownership::Borrow,
                },
                TargetParameterV1 {
                    r#type: hasher_ref,
                    ownership: Ownership::Borrow,
                },
            ],
            returns: unit_ref.clone(),
            return_ownership: ReturnOwnership::Value,
            convention: TargetConventionV1::Leaf,
        };
        let representations = [
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[0]),
                revision: &bindings[3].contract,
                binding: &bindings[3],
            },
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[1]),
                revision: &representation_contract,
                binding: &bindings[2],
            },
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeReturn {
                    r#type: &signature.returns,
                    ownership: ReturnOwnership::Value,
                },
                revision: &bindings[4].contract,
                binding: &bindings[4],
            },
        ];
        let wrappers = [GeneratedBodyAdapterInputV1 {
            binding: &bindings[0],
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &representations,
        }];
        let helpers = [GeneratedBodyAdapterInputV1 {
            binding: &bindings[1],
            ..wrappers[0]
        }];
        let factory = options.body.factories[0].export;
        let implementation = TargetSymbol {
            name: "hashBoolBody".into(),
            ..factory.clone()
        };
        let member = ["hashBool".into(), "compiler".into()];
        let definitions = [GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: TypeId(17),
                role: ValueOperationRoleV1::HashInternal,
                member: None,
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            factory,
            implementation: &implementation,
            member_path: &member,
            wrapper: wrappers[0],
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
