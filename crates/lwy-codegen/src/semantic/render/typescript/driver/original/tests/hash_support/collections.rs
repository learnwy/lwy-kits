//! Collections require the original receiver Hash even without their own Hash derive.
use super::*;
fn port(
    request: &mut TypeEmissionRequest,
    runtime: &NativePackageRef,
    id: &str,
    module: &[&str],
    name: &str,
    source: &DeclSignature,
) -> TargetHelperBindingV1 {
    let revision = revision(id);
    request.helper_contracts.push(HelperContract {
        id: id.into(),
        revision: revision.clone(),
        public_entry: runtime.public_entry.clone(),
        symbols: vec![HelperSymbol {
            id: id.into(),
            signature: source.clone(),
            abi: None,
        }],
        algorithm_revision: super::revision("H-collection-algorithm"),
        data_revisions: vec![],
        catalogue_leaves: vec!["synthetic/hash".into()],
        transitive: vec![],
    });
    TargetHelperBindingV1 {
        requirement: HelperRequirement {
            contract_id: id.into(),
            revision,
            symbols: vec![id.into()],
        },
        symbol_id: id.into(),
        declaration: source.clone(),
        target: TargetSymbol {
            package: runtime.clone(),
            module: module.iter().map(|s| (*s).into()).collect(),
            name: name.into(),
            kind: TargetSymbolKindV1::Function,
        },
        abi: BoundaryAbi::LanguageModule {
            contract: super::revision("H-collection-adapter"),
        },
        convention: TargetConventionV1::Leaf,
        contract: super::revision("H-collection-adapter"),
    }
}
pub(super) fn run(
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    fixture::run(|base, options, validation| {
        let mut request = base.clone();
        request.limits.artifact_files = 40;
        request.graph.nodes.extend([
            TypeNode {
                id: TypeId(21),
                origin: OriginId(1),
                shape: TypeShape::Map {
                    key: TypeId(17),
                    value: TypeId(17),
                },
                derives: vec![],
            },
            TypeNode {
                id: TypeId(22),
                origin: OriginId(1),
                shape: TypeShape::Set(TypeId(17)),
                derives: vec![],
            },
        ]);
        request.graph.roots.extend([TypeId(21), TypeId(22)]);
        let mut structural = options.bound.structural.clone();
        let runtime = structural
            .package
            .dependencies
            .iter()
            .find(|p| p.public_entry == "@learnwy/app-core/runtime")
            .unwrap()
            .clone();
        let mut inputs = options.bound.resource_inputs.clone();
        let GeneratedBodySignatureV1::TypeOperation(hash_signature) =
            options.body.wrappers[0].signature
        else {
            panic!("Hash signature")
        };
        let unit = options.body.helpers[0].binding.declaration.returns.clone();
        let boolean = options.bound.binding_input.facts.types[0].source.clone();
        let symbol = |name: &str| {
            let mut s = frame();
            s.kind = DeclarationKind::BuiltinType;
            s.declaration_path = vec![name.into()];
            s
        };
        let nominals = [symbol("HMap"), symbol("HSet"), symbol("HPrivateHashCell")];
        for (index, declaration) in nominals.iter().enumerate() {
            inputs.declarations.push(DeclarationBindingV1 {
                symbol: declaration.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: (0..if index == 0 { 2 } else { 1 })
                        .map(|i| TypeParameterDecl {
                            name: format!("T{i}"),
                            bounds: vec![],
                        })
                        .collect(),
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            });
        }
        let logical = [
            DeclType::Named {
                symbol: nominals[0].clone(),
                args: vec![
                    DeclArgument::Type(boolean.clone()),
                    DeclArgument::Type(boolean.clone()),
                ],
            },
            DeclType::Named {
                symbol: nominals[1].clone(),
                args: vec![DeclArgument::Type(boolean.clone())],
            },
        ];
        let refs = [
            TargetTypeRefV1::Graph(TypeId(21)),
            TargetTypeRefV1::Graph(TypeId(22)),
        ];
        let attach = DeclSignature {
            parameters: vec![ParameterDecl {
                name: "cell".into(),
                ty: DeclType::Named {
                    symbol: nominals[2].clone(),
                    args: vec![DeclArgument::Type(boolean.clone())],
                },
                ownership: Ownership::Borrow,
            }],
            returns: unit.clone(),
            ..signature()
        };
        let mut attach_declaration = symbol("HAttachPrivateCell");
        attach_declaration.kind = DeclarationKind::Function;
        inputs.declarations.push(DeclarationBindingV1 {
            symbol: attach_declaration,
            origin: OriginId(1),
            body: DeclarationBodyV1::Callable {
                signature: attach.clone(),
            },
        });
        let mut bindings = Vec::new();
        bindings.push(port(
            &mut request,
            &runtime,
            "H-map-attachment",
            &["GeneratedModuleBinderV1", "map"],
            "usePrivateHash",
            &attach,
        ));
        bindings.push(port(
            &mut request,
            &runtime,
            "H-set-attachment",
            &["GeneratedModuleBinderV1", "set"],
            "usePrivateHash",
            &attach,
        ));
        let mut signatures = Vec::new();
        let mut source_signatures = Vec::new();
        for (index, ty) in logical.iter().enumerate() {
            for release in [false, true] {
                let source = DeclSignature {
                    parameters: vec![ParameterDecl {
                        name: "value".into(),
                        ty: ty.clone(),
                        ownership: if release {
                            Ownership::Own
                        } else {
                            Ownership::Borrow
                        },
                    }],
                    returns: if release { unit.clone() } else { ty.clone() },
                    ..signature()
                };
                let name = if release { "release" } else { "clone" };
                let id = format!("H-collection-{index}-{name}");
                let mut declaration = symbol(&format!("HCollection{index}{name}"));
                declaration.kind = DeclarationKind::Function;
                inputs.declarations.push(DeclarationBindingV1 {
                    symbol: declaration,
                    origin: OriginId(1),
                    body: DeclarationBodyV1::Callable {
                        signature: source.clone(),
                    },
                });
                bindings.push(port(
                    &mut request,
                    &runtime,
                    &id,
                    &[
                        "GeneratedModuleBinderV1",
                        if index == 0 { "map" } else { "set" },
                    ],
                    name,
                    &source,
                ));
                source_signatures.push(source);
                signatures.push(ConcreteTargetSignatureV1 {
                    context: TargetContextV1::Call,
                    parameters: vec![TargetParameterV1 {
                        r#type: refs[index].clone(),
                        ownership: if release {
                            Ownership::Own
                        } else {
                            Ownership::Borrow
                        },
                    }],
                    returns: if release {
                        hash_signature.returns.clone()
                    } else {
                        refs[index].clone()
                    },
                    return_ownership: ReturnOwnership::Value,
                    convention: TargetConventionV1::Leaf,
                });
            }
        }
        let leaf = port(
            &mut request,
            &runtime,
            "H-ordinary-leaf",
            &["GeneratedModuleBinderV1"],
            "leaf",
            &source_signatures[0],
        );
        let release = port(
            &mut request,
            &runtime,
            "H-ordinary-release",
            &["GeneratedModuleBinderV1"],
            "release",
            &source_signatures[1],
        );
        bindings.extend([leaf, release]);
        request.helper_contracts.sort_by(|a, b| a.id.cmp(&b.id));
        structural.bindings.extend(bindings.iter().cloned());
        let mut types: Vec<_> = options
            .bound
            .binding_input
            .facts
            .types
            .iter()
            .map(|value| BindingTypeInputV1 {
                source: value.source,
                target: value.target,
            })
            .collect();
        for (source, target) in logical.iter().zip(&refs) {
            types.push(BindingTypeInputV1 { source, target });
        }
        let mut constructors: Vec<_> = options
            .bound
            .binding_input
            .facts
            .constructors
            .iter()
            .map(|value| BindingConstructorInputV1 {
                declaration: value.declaration,
                kind: value.kind,
            })
            .collect();
        constructors.extend([
            BindingConstructorInputV1 {
                declaration: &nominals[0],
                kind: BindingConstructorKindV1::Map,
            },
            BindingConstructorInputV1 {
                declaration: &nominals[1],
                kind: BindingConstructorKindV1::Set,
            },
        ]);
        let facts = TargetBindingPreInputsV1 {
            types: &types,
            constructors: &constructors,
            helpers: &request.helper_contracts,
            package: &structural.package,
            ..*options.bound.binding_input.facts
        };
        let bound = TargetBoundRenderOptionsV1 {
            structural: &structural,
            resource_inputs: &inputs,
            binding_input: TargetBindingRenderInputV1 {
                facts: &facts,
                ..options.bound.binding_input
            },
            ..*options.bound
        };
        let unit_rep = options.body.representations[2];
        let mut positions = Vec::new();
        for (index, signature) in signatures.iter().enumerate() {
            let binding = &bindings[2 + index];
            positions.push(vec![
                GeneratedBodyRepresentationInputV1 {
                    value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[0]),
                    revision: &binding.contract,
                    binding,
                },
                GeneratedBodyRepresentationInputV1 {
                    value: GeneratedBodyValueV1::TypeReturn {
                        r#type: &signature.returns,
                        ownership: ReturnOwnership::Value,
                    },
                    revision: if index % 2 == 1 {
                        unit_rep.revision
                    } else {
                        &binding.contract
                    },
                    binding: if index % 2 == 1 {
                        unit_rep.binding
                    } else {
                        binding
                    },
                },
            ]);
        }
        let mut wrappers = Vec::new();
        let mut helpers = Vec::new();
        for (index, signature) in signatures.iter().enumerate() {
            wrappers.push(GeneratedBodyAdapterInputV1 {
                binding: &bindings[if index % 2 == 0 { 6 } else { 7 }],
                signature: GeneratedBodySignatureV1::TypeOperation(signature),
                representations: &positions[index],
            });
            helpers.push(GeneratedBodyAdapterInputV1 {
                binding: &bindings[2 + index],
                ..wrappers[index]
            });
        }
        let helper_groups: Vec<_> = helpers.iter().map(|h| vec![*h]).collect();
        let factory = options.body.factories[0].export;
        let names = ["cloneMap", "releaseMap", "cloneSet", "releaseSet"];
        let implementations: Vec<_> = names
            .iter()
            .map(|n| TargetSymbol {
                name: format!("{n}Body"),
                ..factory.clone()
            })
            .collect();
        let members: Vec<Vec<String>> = names
            .iter()
            .map(|n| vec![(*n).into(), "compiler".into()])
            .collect();
        let mut definitions = options.body.definitions.to_vec();
        for index in 0..4 {
            definitions.push(GeneratedBodyDefinitionV1 {
                entry: GeneratedBodyEntryV1::TypeOperation {
                    type_id: if index < 2 { TypeId(21) } else { TypeId(22) },
                    role: if index % 2 == 0 {
                        ValueOperationRoleV1::Clone
                    } else {
                        ValueOperationRoleV1::Release
                    },
                    member: None,
                },
                signature: GeneratedBodySignatureV1::TypeOperation(&signatures[index]),
                factory,
                implementation: &implementations[index],
                member_path: &members[index],
                wrapper: wrappers[index],
                helpers: &helper_groups[index],
                control: None,
                origin: OriginId(1),
            });
        }
        let mut all_wrappers = options.body.wrappers.to_vec();
        all_wrappers.extend(wrappers);
        let mut all_helpers = options.body.helpers.to_vec();
        all_helpers.extend(helpers);
        let mut representations = options.body.representations.to_vec();
        for row in &positions {
            for representation in row {
                if !representations.iter().any(|r|r.binding==representation.binding && matches!((r.value,representation.value),(GeneratedBodyValueV1::TypeReturn {r#type:a,..},GeneratedBodyValueV1::TypeReturn {r#type:b,..}) if a==b)){representations.push(*representation);}
            }
        }
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &all_wrappers,
            helpers: &all_helpers,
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
