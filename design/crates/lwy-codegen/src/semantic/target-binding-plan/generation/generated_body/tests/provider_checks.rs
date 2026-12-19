use super::*;
use crate::semantic::target_binding_plan::generated_body::checks::compare;

#[test]
fn consistent_candidate_and_emitter_metadata_cannot_override_the_independent_public_abi() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        let mut wrong_binding = body.wrappers[0].binding.clone();
        wrong_binding.abi = BoundaryAbi::LanguageModule {
            contract: fixture::revision("wrong-abi"),
        };
        // The selected public helper contract and binding.contract stay unchanged.
        let wrong = GeneratedBodyAdapterInputV1 {
            binding: &wrong_binding,
            ..body.wrappers[0]
        };
        let definitions = [GeneratedBodyDefinitionV1 {
            wrapper: wrong,
            ..body.definitions[0]
        }];
        let emissions = [GeneratedBodyEmissionV1 {
            wrapper: wrong,
            ..body.emissions[0]
        }];
        let entries = [GeneratedBodyEntryLinkInputV1 {
            wrapper: wrong,
            ..body.links[0].entries[0]
        }];
        let links = [GeneratedBodyLinkInputV1 {
            entries: &entries,
            ..body.links[0]
        }];
        let wrappers = [wrong];
        let admission = GeneratedBodyAdmissionV1 {
            definitions: &definitions,
            emissions: &emissions,
            links: &links,
            wrappers: &wrappers,
            ..body
        };
        assert!(matches!(
            finalize_generated_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                &[],
                &admission,
                owner
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            }))
        ));
    });
}

#[test]
fn actual_factory_signature_contract_and_representation_approval_are_independent_requirements() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        let wrong = fixture::revision("wrong-factory-signature");
        let factories = [GeneratedBodyFactoryInputV1 {
            signature_contract: &wrong,
            ..body.factories[0]
        }];
        let admission = GeneratedBodyAdmissionV1 {
            factories: &factories,
            ..body
        };
        assert!(
            finalize_generated_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                &[],
                &admission,
                owner
            )
            .is_err()
        );
        let mut contracts = body.contracts.to_vec();
        contracts[0].algorithm_revision = wrong.clone();
        let admission = GeneratedBodyAdmissionV1 {
            contracts: &contracts,
            ..body
        };
        assert!(
            finalize_generated_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                &[],
                &admission,
                owner
            )
            .is_err()
        );
        let representations = [GeneratedBodyRepresentationInputV1 {
            revision: &wrong,
            ..body.representations[0]
        }];
        let admission = GeneratedBodyAdmissionV1 {
            representations: &representations,
            ..body
        };
        assert!(
            finalize_generated_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                &[],
                &admission,
                owner
            )
            .is_err()
        );
    });
}

#[test]
fn binding_identity_keeps_the_full_canonical_key_leaf_and_each_role() {
    let request = super::super::super::super::bound_output_checks::request();
    let probe = Probe::continuing();
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let signature = DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![],
        returns: DeclType::Tuple(vec![]),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    };
    let mut declaration = super::super::super::super::bound_output_checks::symbol("operation");
    declaration.kind = DeclarationKind::Function;
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(declaration),
        arguments: vec![],
        signature,
        finite_call: FiniteCallV1::Ordinary,
    };
    let expected = GeneratedBodyEntryV1::Binding {
        leaf: "fixture/call",
        key: &key,
        role: BindingRoleKindV1::Call,
    };
    owner
        .with_wire(
            &request,
            |k| {
                let owned = super::super::owned::values::Entry::copy(expected, k)?;
                assert!(compare::entry(expected, owned.view(), k)?);
                let other = GeneratedBodyEntryV1::Binding {
                    leaf: "fixture/call",
                    key: &key,
                    role: BindingRoleKindV1::Resume,
                };
                assert!(!compare::entry(expected, other, k)?);
                let other = GeneratedBodyEntryV1::Binding {
                    leaf: "fixture/other",
                    key: &key,
                    role: BindingRoleKindV1::Call,
                };
                assert!(!compare::entry(expected, other, k)?);
                let mut other_key = key.clone();
                other_key.finite_call = FiniteCallV1::ArrayConstruct;
                let other = GeneratedBodyEntryV1::Binding {
                    leaf: "fixture/call",
                    key: &other_key,
                    role: BindingRoleKindV1::Call,
                };
                assert!(!compare::entry(expected, other, k)?);
                Ok::<_, TargetBindingReadErrorV1>(())
            },
            super::super::super::super::error::rejected,
        )
        .unwrap();

    for budget in [0, 1] {
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        owner.tighten_steps(owner.performed() + budget).unwrap();
        let empty_leaf = GeneratedBodyEntryV1::Binding {
            leaf: "",
            key: &key,
            role: BindingRoleKindV1::Call,
        };
        use crate::semantic::cleanup_observer as observer;
        observer::reset();
        let observation = observer::begin();
        owner
            .with_wire(
                &request,
                |k| {
                    k.begin_limit_capture("binding-slot");
                    let result = super::super::owned::values::Entry::copy(empty_leaf, k);
                    assert!(matches!(
                        result,
                        Err(TargetBindingReadErrorV1::Resource(
                            TargetResourceReadErrorV1::Limit
                        ))
                    ));
                    if budget == 0 {
                        let (_, bound, _) = k.take_limit_capture();
                        assert_eq!(bound, Some(("steps", 1, 0)));
                    }
                    Ok::<_, TargetBindingReadErrorV1>(())
                },
                super::super::super::super::error::rejected,
            )
            .unwrap();
        drop(observation);
        assert_eq!(observer::live_delta(), 0);
    }
}

#[test]
fn approved_metadata_cannot_resolve_a_helper_type_outside_the_actual_resource() {
    let f = Fixture::new();
    let probe = Probe::continuing();
    f.with_ready(&probe, 256, |prepared, assembly, body, owner| {
        let mut signature = match body.helpers[0].signature {
            GeneratedBodySignatureV1::TypeOperation(s) => s.clone(),
            _ => unreachable!(),
        };
        signature.returns = TargetTypeRefV1::Graph(TypeId(999));
        let representation = GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeReturn {
                r#type: &signature.returns,
                ownership: ReturnOwnership::Value,
            },
            ..body.representations[0]
        };
        let representation_list = [representation];
        let helper = GeneratedBodyAdapterInputV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &representation_list,
            ..body.helpers[0]
        };
        let helpers = [helper];
        let representations = [body.representations[0], representation];
        let definitions = [GeneratedBodyDefinitionV1 {
            helpers: &helpers,
            ..body.definitions[0]
        }];
        let emissions = [GeneratedBodyEmissionV1 {
            helpers: &helpers,
            ..body.emissions[0]
        }];
        let entries = [GeneratedBodyEntryLinkInputV1 {
            helpers: &helpers,
            ..body.links[0].entries[0]
        }];
        let links = [GeneratedBodyLinkInputV1 {
            entries: &entries,
            ..body.links[0]
        }];
        let admission = GeneratedBodyAdmissionV1 {
            definitions: &definitions,
            emissions: &emissions,
            links: &links,
            helpers: &helpers,
            representations: &representations,
            ..body
        };
        assert!(matches!(
            finalize_generated_target_bound_types_with_work_v1(
                &prepared,
                &assembly,
                &[],
                &admission,
                owner
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::GraphInvalid,
                ..
            }))
        ));
    });
}
