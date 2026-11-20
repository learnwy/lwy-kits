//! Independent A remains authoritative when every later candidate table changes to B.
use super::*;

#[test]
fn early_hash_relation_survives_preparation_and_rejects_later_consistent_representations() {
    let mut f = Fixture::new();
    f.request.graph.nodes[0].shape = TypeShape::Scalar(ScalarKind::Unit);
    let hasher = base::symbol("InternalHasher");
    let declaration = DeclarationBindingV1 {
        symbol: hasher.clone(),
        origin: OriginId(1),
        body: DeclarationBodyV1::Type {
            type_parameters: vec![],
            const_parameters: vec![],
            codec_profile_parameters: vec![],
        },
    };
    f.projection.declarations.push(declaration.clone());
    let issuer_key = HelperKeyV1 {
        contract_id: f.representation.requirement.contract_id.clone(),
        revision: f.representation.requirement.revision.clone(),
        symbol: f.representation.symbol_id.clone(),
    };
    let selected = [InternalHasherSupportSelectionV1 {
        declaration: &hasher,
        origin: OriginId(1),
        argument_issuer: &issuer_key,
        representation_contract: &f.representation_revision,
    }];
    let approved = [InternalHasherRepresentationApprovalV1 {
        declaration: &declaration,
        argument_issuer: &f.representation,
        representation_contract: &f.representation_revision,
    }];
    let trusted = InternalHasherAdmissionContextV1 {
        binding: &f.projection.binding,
        profile: &f.package.profile,
        approved: &approved,
    };
    let loan = InternalHasherSupportInputsV1 {
        selected: &selected,
        admission: &trusted,
    };
    let structural = TargetRenderOptionsV1 {
        package: f.package.clone(),
        bindings: vec![f.representation.clone()],
        opaque: vec![],
        layouts: vec![],
    };
    let inputs = TargetResourceInputsV1 {
        declarations: f.projection.declarations.clone(),
        support_types: vec![],
    };
    check_empty_opaque_scan(
        &f.request,
        &inputs,
        &f.projection.binding,
        &loan,
        &structural,
    );
    let array = base::symbol("Array");
    let result = base::symbol("Result");
    let size_error = base::symbol("SizeError");
    struct Empty;
    impl TargetArtifactBytesV1 for Empty {
        fn get(&self, _: &str) -> Option<&[u8]> {
            None
        }
    }
    let facts = TargetBindingPreInputsV1 {
        contract: &f.plan.contract,
        binding: &f.projection.binding,
        library: &f.plan.library,
        bundle_content: &f.plan.bundle_content,
        builtins: &[],
        constructors: &[],
        native_events: &[],
        index: &[],
        catalogue_leaves: &[],
        grammar_leaves: &[],
        resources: &[],
        operations: &[],
        declarations: &[],
        types: &[],
        scalars: &[],
        array: &array,
        result: &result,
        size_error: &size_error,
        name_limits: BindingNameLimitsV1 {
            token: 100_000,
            qualified: 200_000,
            path: 1_000_000,
        },
        package: &f.package,
        helpers: &f.request.helper_contracts,
        finite_helpers: &[],
        occupied: &[],
        dependency_artifacts: &Empty,
    };
    let validation = RenderValidationContext {
        semantics: f.request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = TargetBindingPreContextV1 {
        request: &f.request,
        structural: &structural,
        binding: &f.projection.binding,
        resource_inputs: &inputs,
        internal_hasher: Some(&loan),
        validation: &validation,
        facts: &facts,
        artifact_path: "binding.json",
    };
    let probe = Probe::continuing();
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
    let prepared = prepare_target_binding_plan_with_work_v1(&f.plan, &context, &mut owner).unwrap();
    // Consistently mapping the non-value source declaration to an ordinary scalar is forbidden.
    let unit_declaration = base::symbol("Bool");
    let target = TargetTypeRefV1::Graph(TypeId(17));
    for source_symbol in [&unit_declaration, &hasher] {
        let source = DeclType::Named {
            symbol: source_symbol.clone(),
            args: vec![],
        };
        let source_types = [BindingTypeInputV1 {
            source: &source,
            target: &target,
        }];
        let scalars = [BindingScalarInputV1 {
            declaration: source_symbol,
            kind: ScalarKind::Unit,
        }];
        let view = prepared.read_with_work(&mut owner).unwrap();
        let result = view.types.with_checked_metadata(
            &mut owner,
            |request, closure, layouts, k| {
                let inputs =
                    crate::semantic::target_binding_plan::semantic_inputs::SemanticInputs {
                        facts: TargetBindingPreInputsV1 {
                            types: &source_types,
                            scalars: &scalars,
                            ..facts
                        },
                        view: crate::semantic::target_binding_plan::semantic_inputs::Metadata {
                            request,
                            declarations: &closure.declarations,
                            definitions: &closure.definitions,
                            type_map: &closure.type_map,
                            layouts,
                            origins:
                                crate::semantic::target_binding_plan::semantic_inputs::Origins::new(
                                    &request.origins,
                                ),
                        },
                        final_input: None,
                    };
                crate::semantic::target_binding_plan::projection::matches(
                    &source, &target, &inputs, k,
                )
            },
            crate::semantic::target_binding_plan::error::rejected,
        );
        if source_symbol == &hasher {
            assert!(result.is_err());
        } else {
            result.unwrap();
        }
    }
    let signature = ConcreteTargetSignatureV1 {
        context: TargetContextV1::Call,
        parameters: vec![
            TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(TypeId(17)),
                ownership: Ownership::Borrow,
            },
            TargetParameterV1 {
                r#type: TargetTypeRefV1::Library {
                    declaration: hasher.clone(),
                    arguments: vec![],
                },
                ownership: Ownership::Borrow,
            },
        ],
        returns: TargetTypeRefV1::Graph(TypeId(17)),
        return_ownership: ReturnOwnership::Value,
        convention: TargetConventionV1::Leaf,
    };
    let capability = GeneratedFactoryLinkCapabilityV1 {
        contract: f.body_contract.clone(),
    };
    let profile = GeneratedBodyProfileV1 {
        profile: &f.package.profile,
        contract: &f.body_contract,
        mode: GeneratedBodyProfileModeV1::ExecutableFactory,
        factory_link: Some(&capability),
    };
    let factories = [GeneratedBodyFactoryRequirementV1 {
        export: &f.expected_factory,
        signature_contract: &f.body_contract,
        origin: OriginId(1),
    }];
    let member = ["private".into(), "hash".into()];
    for later_b in [false, true] {
        let b = revision("unapproved-B");
        let representations = [
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[0]),
                revision: &f.representation_revision,
                binding: &f.helper,
            },
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[1]),
                revision: if later_b {
                    &b
                } else {
                    &f.representation_revision
                },
                binding: &f.representation,
            },
            GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeReturn {
                    r#type: &signature.returns,
                    ownership: ReturnOwnership::Value,
                },
                revision: &f.representation_revision,
                binding: &f.helper,
            },
        ];
        let wrapper = GeneratedBodyAdapterInputV1 {
            binding: &f.wrapper,
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &representations,
        };
        let helpers = [GeneratedBodyAdapterInputV1 {
            binding: &f.helper,
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &representations,
        }];
        let wrappers = [wrapper];
        let definitions = [GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: TypeId(17),
                role: ValueOperationRoleV1::HashInternal,
                member: None,
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            factory: &f.expected_factory,
            implementation: &f.expected_implementation,
            member_path: &member,
            wrapper,
            helpers: &helpers,
            control: None,
            origin: OriginId(1),
        }];
        let body = GeneratedBodyPreInputsV1 {
            profile: &profile,
            factories: &factories,
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &helpers,
            representations: &representations,
            contracts: &f.contracts,
        };
        let result = prepared.validate_generated_pre_inputs_with_work_v1(&body, &mut owner);
        if later_b {
            assert!(matches!(result, Err(SourceTypeRenderErrorV1::Rejected(_))));
        } else {
            result.unwrap();
        }
    }
}

// Use the same independently approved Hash relation as the positional positive.
fn check_empty_opaque_scan(
    request: &TypeEmissionRequest,
    inputs: &TargetResourceInputsV1,
    binding: &TargetRequestBindingV1,
    loan: &InternalHasherSupportInputsV1<'_>,
    structural: &TargetRenderOptionsV1,
) {
    use crate::semantic::target_resource::kernel::internal_hasher::{admit, scan_observer};
    use std::rc::Rc;
    for mode in 0..3 {
        let mut options = structural.clone();
        let rows = if mode == 0 { 3 } else { 128 };
        options.opaque = vec![
            OpaqueBindingV1 {
                declaration: loan.selected[0].declaration.clone(),
                role: OpaqueRole::Effect,
                representation: loan.selected[0].representation_contract.clone(),
                type_arity: 0,
                operations: vec![]
            };
            rows
        ];
        let probe = Rc::new(Probe::continuing());
        let control = SourceRenderControlV1 {
            probe: probe.as_ref(),
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        // Expenditure is inherited by the scan; no replacement Work is created.
        for _ in 0..17 {
            owner.unit().unwrap();
        }
        let spent = owner.performed();
        let visits = Rc::new(Cell::new(0usize));
        let previous = Rc::new(Cell::new(None));
        let counted = visits.clone();
        let charged = previous.clone();
        let cancel = probe.clone();
        scan_observer::set(Some(Box::new(move |k| {
            let now = k.performed();
            if let Some(before) = charged.get() {
                assert!(now > before, "each empty outer row consumes original Work");
            }
            charged.set(Some(now));
            counted.set(counted.get() + 1);
            if mode == 1 && counted.get() == 1 {
                k.tighten_steps(now + 3).unwrap();
            }
            if mode == 2 && counted.get() == 3 {
                cancel.state.set(RenderControlStateV1::Cancelled);
                cancel.at.set(0);
            }
        })));
        let result = owner.with_wire(
            request,
            |k| {
                admit(
                    request,
                    &inputs.declarations,
                    binding,
                    Some(&options.package.profile),
                    Some(loan),
                    Some(&options),
                    k,
                )
            },
            |error| RenderRejected {
                code: if error == TargetResourceReadErrorV1::Limit {
                    RenderRejectCode::Limit
                } else {
                    RenderRejectCode::ContractMismatch
                },
                issue: ValidationIssue::Steps,
                diagnostics: vec![],
            },
        );
        scan_observer::set(None);
        assert!(owner.performed() > spent);
        if mode == 0 {
            assert_eq!(visits.get(), rows);
            drop(result.unwrap());
        } else {
            assert!(
                visits.get() > 0 && visits.get() < rows,
                "stop occurs within the outer scan, before adoption"
            );
            if mode == 1 {
                assert!(matches!(
                    result,
                    Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                        code: RenderRejectCode::Limit,
                        ..
                    }))
                ));
            } else {
                assert!(matches!(result, Err(SourceTypeRenderErrorV1::Cancelled)));
            }
        }
    }
}
