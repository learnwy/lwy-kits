use super::*;
#[test]
fn independent_approval_rejects_early_b_and_accepts_separately_approved_b() {
    let mut fixture = HashFixture::new();
    assert!(fixture.assemble(&fixture.approved).is_ok());
    let b = revision("representation-B");
    assert!(fixture.assemble(&b).is_err());
    fixture.approved = b;
    assert!(fixture.assemble(&fixture.approved).is_ok());
}
#[test]
fn non_value_rejects_own_value_wrong_position_receiver_result_and_public_use() {
    for mutation in 0..8 {
        let mut fixture = HashFixture::new();
        let operation = &mut fixture.types.api.operations[0];
        match mutation {
            0 => {
                operation.signature.parameters[1].ownership = Ownership::Own;
                operation.ownership[1] = Ownership::Own;
            }
            1 => {
                operation.signature.parameters[1].ownership = Ownership::Value;
                operation.ownership[1] = Ownership::Value;
            }
            2 => operation.signature.parameters.swap(0, 1),
            3 => {
                operation.signature.parameters[0].r#type =
                    operation.signature.parameters[1].r#type.clone()
            }
            4 => operation.signature.returns = operation.signature.parameters[1].r#type.clone(),
            5 => operation.visibility = TargetVisibilityV1::Public,
            6 => operation.role = ValueOperationRoleV1::Clone,
            _ => operation.signature.context = TargetContextV1::None,
        }
        assert!(
            fixture.assemble(&fixture.approved).is_err(),
            "mutation {mutation}"
        );
    }
}
#[test]
fn non_value_rejects_value_collision_nested_alias_and_unused_selection() {
    for mutation in 0..4 {
        let mut fixture = HashFixture::new();
        match mutation {
            0 => fixture.inputs.support_types.push(SupportTypeDefinitionV1 {
                reference: TargetTypeRefV1::Library {
                    declaration: fixture.hasher.clone(),
                    arguments: vec![],
                },
                origin: OriginId(1),
                derives: vec![],
                shape: ProjectedTypeShapeV1::Tuple(vec![]),
            }),
            1 => {
                fixture.inputs.support_types[0].shape = ProjectedTypeShapeV1::List(
                    fixture.types.api.operations[0].signature.parameters[1]
                        .r#type
                        .clone(),
                )
            }
            2 => {
                fixture.request.graph.nodes[0].shape = TypeShape::Record {
                    identity: ConcreteTypeIdentity {
                        declaration: fixture.hasher.clone(),
                        type_arguments: vec![],
                        const_arguments: vec![],
                        argument_order: vec![],
                    },
                    fields: vec![],
                };
            }
            _ => {
                fixture.types.api.operations.clear();
                fixture.projection.operation_links.clear();
            }
        }
        assert!(
            fixture.assemble(&fixture.approved).is_err(),
            "mutation {mutation}"
        );
    }
}
#[test]
fn mixed_canonical_closure_keeps_graph_prefix_and_value_edges_across_non_value_holes() {
    let mut fixture = HashFixture::new();
    let declaration = symbol("ZList", DeclarationKind::Alias);
    let reference = TargetTypeRefV1::Library {
        declaration: declaration.clone(),
        arguments: vec![],
    };
    fixture.inputs.declarations.push(DeclarationBindingV1 {
        symbol: declaration,
        origin: OriginId(1),
        body: DeclarationBodyV1::Type {
            type_parameters: vec![],
            const_parameters: vec![],
            codec_profile_parameters: vec![],
        },
    });
    fixture.inputs.support_types.push(SupportTypeDefinitionV1 {
        reference: reference.clone(),
        origin: OriginId(1),
        derives: vec![],
        shape: ProjectedTypeShapeV1::List(TargetTypeRefV1::Graph(TypeId(17))),
    });
    let mut value_operation = fixture.types.api.operations[0].clone();
    value_operation.role = ValueOperationRoleV1::Clone;
    value_operation.signature.parameters.truncate(1);
    value_operation.ownership.truncate(1);
    value_operation.signature.returns = reference.clone();
    fixture.types.api.operations.push(value_operation);
    fixture.with_input(&fixture.approved, |_, options, validation| {
        let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 { probe: &probe, max_work_between_polls: 1 };
        let mut owner = SourceTargetWorkV1::new(&fixture.request, &control, None).unwrap();
        let closure = target_definition_closure_from_assembly_with_work_v1(&fixture.request, &fixture.types.api, options, validation, &mut owner).unwrap();
        assert_eq!(closure.type_map[0].type_id, TypeId(17));
        assert!(matches!(closure.definitions[closure.type_map[0].definition.0 as usize].body, DefinitionBodyV1::RequestNode { type_id: TypeId(17) }));
        let hasher = closure.definitions.iter().find(|d| matches!(d.body, DefinitionBodyV1::InternalHasherBorrow { .. })).unwrap();
        let list = closure.definitions.iter().find(|d| matches!(&d.body, DefinitionBodyV1::LibraryInstance { reference: actual, .. } if *actual == reference)).unwrap();
        assert!(hasher.id < list.id);
        assert!(matches!(list.body, DefinitionBodyV1::LibraryInstance { shape: ProjectedTypeShapeV1::List(id), .. } if id == closure.type_map[0].definition));
    });
}
#[test]
fn duplicate_selected_and_approved_relations_reject_instead_of_collapsing() {
    let fixture = HashFixture::new();
    fixture.with_input(&fixture.approved, |input, options, validation| {
        let selection = &input.selected[0];
        let selected = [
            InternalHasherSupportSelectionV1 {
                declaration: selection.declaration,
                origin: selection.origin,
                argument_issuer: selection.argument_issuer,
                representation_contract: selection.representation_contract,
            },
            InternalHasherSupportSelectionV1 {
                declaration: selection.declaration,
                origin: selection.origin,
                argument_issuer: selection.argument_issuer,
                representation_contract: selection.representation_contract,
            },
        ];
        let approval = &input.admission.approved[0];
        let approved = [
            InternalHasherRepresentationApprovalV1 {
                declaration: approval.declaration,
                argument_issuer: approval.argument_issuer,
                representation_contract: approval.representation_contract,
            },
            InternalHasherRepresentationApprovalV1 {
                declaration: approval.declaration,
                argument_issuer: approval.argument_issuer,
                representation_contract: approval.representation_contract,
            },
        ];
        let context = InternalHasherAdmissionContextV1 {
            binding: input.admission.binding,
            profile: input.admission.profile,
            approved: &approved,
        };
        for bad in [
            InternalHasherSupportInputsV1 {
                selected: &selected,
                admission: input.admission,
            },
            InternalHasherSupportInputsV1 {
                selected: input.selected,
                admission: &context,
            },
        ] {
            let options = TargetTypeAssemblyOptionsV1 {
                structural: options.structural,
                binding: options.binding,
                resource_inputs: options.resource_inputs,
                internal_hasher: Some(&bad),
            };
            let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            };
            let mut owner = SourceTargetWorkV1::new(&fixture.request, &control, None).unwrap();
            assert!(matches!(
                target_definition_closure_from_assembly_with_work_v1(
                    &fixture.request,
                    &fixture.types.api,
                    &options,
                    validation,
                    &mut owner
                ),
                Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::GraphInvalid,
                    ..
                }))
            ));
        }
    });
}
