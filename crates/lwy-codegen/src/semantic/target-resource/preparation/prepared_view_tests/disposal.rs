use super::*;

#[test]
fn deep_and_wide_self_metadata_disposes_after_stop_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            for wide in [false, true] {
                for (stop, latched) in [
                    (RenderControlStateV1::Cancelled, false),
                    (RenderControlStateV1::Cancelled, true),
                    (RenderControlStateV1::Invalidated, false),
                    (RenderControlStateV1::Invalidated, true),
                ] {
                    let mut request = request();
                    request.limits.steps = 40_000_000;
                    request.limits.artifact_bytes = 4_000_000;
                    let binding = binding();
                    let structural = structural(&binding);
                    let mut inputs = inputs();
                    let mut method = symbol("method", DeclarationKind::Method);
                    method.occurrence = Some(0);
                    let mut returns = DeclType::SelfType;
                    if wide {
                        returns = DeclType::Tuple((0..4096).map(|_| DeclType::SelfType).collect());
                    } else {
                        for _ in 0..2048 {
                            returns = DeclType::Tuple(vec![returns]);
                        }
                    }
                    inputs.declarations.push(DeclarationBindingV1 {
                        symbol: method,
                        origin: OriginId(1),
                        body: DeclarationBodyV1::Callable {
                            signature: DeclSignature {
                                type_parameters: vec![],
                                const_parameters: vec![],
                                codec_profile_parameters: vec![],
                                parameters: vec![],
                                returns,
                                return_ownership: ReturnOwnership::Value,
                                call_mode: DeclCallMode::Sync,
                                effects: vec![],
                            },
                        },
                    });
                    let options = TargetTypeAssemblyOptionsV1 {
                        internal_hasher: None,
                        structural: &structural,
                        binding: &binding,
                        resource_inputs: &inputs,
                    };
                    let validation = RenderValidationContext {
                        semantics: request.graph.semantics.clone(),
                        opaque_declarations: vec![],
                    };
                    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
                    let control = SourceRenderControlV1 {
                        probe: &probe,
                        max_work_between_polls: 256,
                    };
                    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
                    let view = prepare_target_type_view_with_work_v1(
                        &request,
                        &options,
                        &validation,
                        &mut owner,
                    )
                    .unwrap();
                    probe.0.set(stop);
                    if latched {
                        let error = owner.poll().unwrap_err();
                        assert!(matches!(
                            (stop, error),
                            (
                                RenderControlStateV1::Cancelled,
                                SourceTypeRenderErrorV1::Cancelled
                            ) | (
                                RenderControlStateV1::Invalidated,
                                SourceTypeRenderErrorV1::Invalidated
                            )
                        ));
                    }
                    let polls = probe.1.get();
                    crate::semantic::cleanup_observer::reset();
                    let allocation = crate::semantic::cleanup_observer::begin();
                    drop(view); // Observe the complete real Drop, including all field destructors.
                    drop(allocation);
                    assert_eq!(
                        crate::semantic::cleanup_observer::allocation_counts(),
                        (0, 0)
                    );
                    assert_eq!(polls, probe.1.get());
                    // The test owns its original recursive DTO and drains it independently.
                    if let DeclarationBodyV1::Callable { signature } =
                        &mut inputs.declarations[1].body
                    {
                        let mut pending = vec![std::mem::replace(
                            &mut signature.returns,
                            DeclType::SelfType,
                        )];
                        while let Some(value) = pending.pop() {
                            if let DeclType::Tuple(values) = value {
                                pending.extend(values);
                            }
                        }
                    }
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
#[test]
fn nominal_recursive_support_is_finite_and_missing_body_is_not_postponed() {
    let request = request();
    let binding = binding();
    let structural = structural(&binding);
    let node = symbol("Node", DeclarationKind::Record);
    let list = symbol("Nodes", DeclarationKind::Alias);
    let node_ref = TargetTypeRefV1::Library {
        declaration: node.clone(),
        arguments: vec![],
    };
    let list_ref = TargetTypeRefV1::Library {
        declaration: list.clone(),
        arguments: vec![],
    };
    let mut inputs = TargetResourceInputsV1 {
        declarations: [node.clone(), list.clone()]
            .into_iter()
            .map(|symbol| DeclarationBindingV1 {
                symbol,
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            })
            .collect(),
        support_types: vec![
            SupportTypeDefinitionV1 {
                reference: node_ref.clone(),
                origin: OriginId(1),
                derives: vec![],
                shape: ProjectedTypeShapeV1::Record {
                    identity: ProjectedIdentityV1 {
                        declaration: node,
                        type_arguments: vec![],
                        const_arguments: vec![],
                        argument_order: vec![],
                    },
                    fields: vec![ProjectedFieldV1 {
                        name: "children".into(),
                        wire_name: "children".into(),
                        ty: list_ref.clone(),
                        optional: false,
                        visibility: Visibility::Public,
                        origin: OriginId(1),
                    }],
                },
            },
            SupportTypeDefinitionV1 {
                reference: list_ref.clone(),
                origin: OriginId(1),
                derives: vec![],
                shape: ProjectedTypeShapeV1::List(node_ref.clone()),
            },
        ],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    {
        let options = TargetTypeAssemblyOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &binding,
            resource_inputs: &inputs,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                .unwrap();
        assert!(matches!(
            view.definition_with_work(&node_ref, &mut owner)
                .unwrap()
                .body,
            DefinitionBodyV1::LibraryInstance {
                shape: ProjectedTypeShapeV1::Record { .. },
                ..
            }
        ));
        assert!(matches!(
            view.definition_with_work(&list_ref, &mut owner)
                .unwrap()
                .body,
            DefinitionBodyV1::LibraryInstance {
                shape: ProjectedTypeShapeV1::List(_),
                ..
            }
        ));
    }
    inputs.support_types.pop();
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(
        prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner).is_err()
    );
}

#[test]
fn insufficient_disposal_reserve_rejects_at_real_boundary_before_any_adoption() {
    let request = request();
    let binding = binding();
    let structural = structural(&binding);
    let mut inputs = inputs();
    let mut method = symbol("wide", DeclarationKind::Method);
    method.occurrence = Some(1);
    inputs.declarations.push(DeclarationBindingV1 {
        symbol: method,
        origin: OriginId(1),
        body: DeclarationBodyV1::Callable {
            signature: DeclSignature {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
                parameters: vec![],
                returns: DeclType::Tuple((0..4096).map(|_| DeclType::SelfType).collect()),
                return_ownership: ReturnOwnership::Value,
                call_mode: DeclCallMode::Sync,
                effects: vec![],
            },
        },
    });
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    super::super::preparation_observer::reset();
    let mut measuring = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    drop(
        prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut measuring)
            .unwrap(),
    );
    let (attempt, reserves, adoptions) = super::super::preparation_observer::counts();
    let (spent, capacity) = attempt.unwrap();
    assert_eq!(reserves, 1);
    assert_eq!(adoptions, 2);
    // Tighten the owner, leaving the identical request bytes and sizing inputs intact.
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    owner.tighten_steps(spent + capacity as u64 - 1).unwrap();
    super::super::preparation_observer::reset();
    let result = prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner);
    assert!(matches!(
        result,
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::Limit,
            ..
        }))
    ));
    assert_eq!(
        super::super::preparation_observer::counts(),
        (Some((spent, capacity)), 0, 0)
    );
    // Rejection did not consume or replace the caller's supplied forest.
    assert!(matches!(
        inputs.support_types[0].shape,
        ProjectedTypeShapeV1::List(TargetTypeRefV1::Graph(TypeId(17)))
    ));
}

#[test]
fn cleanup_allocation_observer_detects_real_allocation_and_reallocation() {
    crate::semantic::cleanup_observer::reset();
    let observation = crate::semantic::cleanup_observer::begin();
    let mut bytes = Vec::<u8>::with_capacity(1);
    bytes.push(1);
    bytes.reserve_exact(4096);
    std::hint::black_box(&bytes);
    drop(bytes);
    drop(observation);
    let (allocations, reallocations) = crate::semantic::cleanup_observer::allocation_counts();
    assert!(allocations > 0);
    assert!(reallocations > 0);
}
