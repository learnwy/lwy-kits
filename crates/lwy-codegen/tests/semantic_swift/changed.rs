use super::*;

#[test]
fn swift_changed_nominal_graph_emits_finite_recursive_witnesses_and_original_resource() {
    let (request, options, validation) = nominal::inputs();
    let binding = support::binding();
    let metadata = nominal::resource_inputs(&request);
    let probe = Probe(RenderControlStateV1::Continue);
    let source_options = SourceTargetRenderOptionsV1 {
        structural: &options,
        binding: &binding,
        resource_inputs: &metadata,
        internal_hasher: None,
        control: SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
    };
    let owned = render_swift_source_types_v1(&request, &source_options, &validation)
        .expect("actual public nominal ports");
    let output = owned.read(&source_options.control).unwrap();
    let clone = output
        .api
        .operations
        .iter()
        .find(|op| op.type_id == TypeId(410) && op.role == ValueOperationRoleV1::Clone)
        .unwrap();
    assert_eq!(clone.signature.returns, TargetTypeRefV1::Graph(TypeId(410)));
    assert_eq!(clone.return_ownership, ReturnOwnership::Owned);
    let project = output
        .api
        .operations
        .iter()
        .find(|op| {
            op.type_id == TypeId(400)
                && op.role == ValueOperationRoleV1::Project
                && op.member.as_deref() == Some("count")
        })
        .expect("indexed actual member");
    assert_eq!(project.signature.returns, TargetTypeRefV1::Graph(TypeId(7)));
    assert_eq!(project.ownership, vec![Ownership::Borrow]);
    let optional = output
        .api
        .operations
        .iter()
        .find(|op| {
            op.type_id == TypeId(400)
                && op.role == ValueOperationRoleV1::Project
                && op.member.as_deref() == Some("name")
        })
        .unwrap();
    assert_eq!(
        optional.signature.returns,
        metadata.support_types[0].reference
    );
    assert_eq!(optional.return_ownership, ReturnOwnership::Owned);
    let resource = output
        .rendered
        .files
        .iter()
        .find(|file| file.path == "lwy.target-type-resource.v1.json")
        .unwrap();
    let admission = TargetResourceAdmissionV1 {
        expected_binding: binding,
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
    let bundle = Bundle(&output.rendered.files);
    let resolved = read_target_type_resource_v1(&resource.bytes, &admission, &bundle)
        .expect("fresh actual nominal resource");
    let op = resolved
        .operation(
            &admission.expected_binding,
            TypeId(410),
            ValueOperationRoleV1::Clone,
            None,
            None,
        )
        .unwrap();
    let span = resolved.symbol(&op.target).unwrap();
    let file = output
        .rendered
        .files
        .iter()
        .find(|file| file.path == span.target.artifact)
        .unwrap();
    assert!(
        std::str::from_utf8(
            &file.bytes[span.declaration_start as usize..span.declaration_end as usize]
        )
        .unwrap()
        .contains(&op.target.name)
    );
    let project = resolved
        .operation(
            &admission.expected_binding,
            TypeId(400),
            ValueOperationRoleV1::Project,
            Some("count".into()),
            None,
        )
        .unwrap();
    let span = resolved.symbol(&project.target).unwrap();
    assert_eq!(span.origin, OriginId(2));
    assert!(
        output
            .rendered
            .origins
            .mappings
            .iter()
            .any(|mapping| mapping.origins == vec![OriginId(2)]
                && mapping.generated.start == span.declaration_start
                && mapping.generated.end == span.declaration_end)
    );
    nominal::export_if_selected(output);
}

#[test]
fn swift_changed_public_json_item_compositions_keep_original_type_and_owned_lease_signatures() {
    let (mut request, options, validation) = inputs();
    for (id, shape) in [
        (700, TypeShape::Scalar(ScalarKind::Json)),
        (701, TypeShape::List(TypeId(700))),
        (702, TypeShape::Presence(TypeId(700))),
    ] {
        request.graph.nodes.push(TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape,
            derives: vec![],
        });
        request.graph.roots.push(TypeId(id));
    }
    let output = render_swift_v1(&request, &options, &validation)
        .expect("public CoreCollections JSON packing/projection exists");
    for id in [TypeId(701), TypeId(702)] {
        let clone = output
            .api
            .operations
            .iter()
            .find(|operation| {
                operation.type_id == id && operation.role == ValueOperationRoleV1::Clone
            })
            .expect("actual ordinary root clone");
        assert_eq!(clone.signature.returns, TargetTypeRefV1::Graph(id));
        assert_eq!(clone.return_ownership, ReturnOwnership::Owned);
    }
}

#[test]
fn swift_changed_library_unit_release_keeps_the_real_library_reference() {
    let (mut request, options, validation) = inputs();
    request.graph.nodes.retain(|n| n.id != TypeId(100));
    request.graph.roots.retain(|id| *id != TypeId(100));
    let declaration = support::symbol("Unit", DeclarationKind::BuiltinType);
    let reference = TargetTypeRefV1::Library {
        declaration: declaration.clone(),
        arguments: vec![],
    };
    let binding = support::binding();
    let metadata = TargetResourceInputsV1 {
        declarations: vec![DeclarationBindingV1 {
            symbol: declaration,
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        }],
        support_types: vec![SupportTypeDefinitionV1 {
            reference: reference.clone(),
            origin: OriginId(1),
            derives: vec![],
            shape: SupportTypeShapeV1::Scalar(ScalarKind::Unit),
        }],
    };
    let probe = Probe(RenderControlStateV1::Continue);
    let source = SourceTargetRenderOptionsV1 {
        structural: &options,
        binding: &binding,
        resource_inputs: &metadata,
        internal_hasher: None,
        control: SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
    };
    let owned = render_swift_source_types_v1(&request, &source, &validation)
        .expect("actual Library Unit support");
    let output = owned.read(&source.control).unwrap();
    let release = output
        .api
        .operations
        .iter()
        .find(|op| op.type_id == TypeId(81) && op.role == ValueOperationRoleV1::Release)
        .unwrap();
    assert_eq!(release.signature.returns, reference);
    assert!(
        !output
            .rendered
            .symbols
            .iter()
            .any(|s| s.key.ty == TypeId(100))
    );
}
