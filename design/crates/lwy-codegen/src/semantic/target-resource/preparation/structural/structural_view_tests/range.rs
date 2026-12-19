//! Real structural Range admission, with no host request binding or output resource.
use super::*;
use crate::semantic::range_protocol::*;
fn named(symbol: &RenderSymbolId, args: Vec<DeclArgument>) -> DeclType {
    DeclType::Named {
        symbol: symbol.clone(),
        args,
    }
}
fn signature(parameter: DeclType, returns: DeclType) -> DeclSignature {
    DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![ParameterDecl {
            name: "value".into(),
            ty: parameter,
            ownership: Ownership::Value,
        }],
        returns,
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
#[test]
fn genuine_structural_range_imports_once_and_traverses_the_original_attachment() {
    let (mut request, mut options, _) = ordinary();
    request.helper_contracts.clear();
    options.bindings.clear();
    options.opaque.clear();
    options.layouts.clear();
    let range_symbol = symbol("Range", DeclarationKind::BuiltinType);
    let wire = symbol("RangeWireUInt8V1", DeclarationKind::Record);
    let integer = symbol("UInt8", DeclarationKind::BuiltinType);
    let result = symbol("Result", DeclarationKind::BuiltinType);
    let range_type = named(
        &range_symbol,
        vec![DeclArgument::Type(named(&integer, vec![]))],
    );
    let wire_type = named(&wire, vec![]);
    let to_signature = signature(
        range_type.clone(),
        named(
            &result,
            vec![
                DeclArgument::Type(wire_type.clone()),
                DeclArgument::Type(named(&symbol("EncodeError", DeclarationKind::Enum), vec![])),
            ],
        ),
    );
    let from_signature = signature(
        wire_type,
        named(
            &result,
            vec![
                DeclArgument::Type(range_type),
                DeclArgument::Type(named(&symbol("DecodeError", DeclarationKind::Enum), vec![])),
            ],
        ),
    );
    request.graph.nodes = [
        (2, TypeShape::Scalar(ScalarKind::UInt8)),
        (3, TypeShape::Scalar(ScalarKind::Bool)),
        (4, TypeShape::Scalar(ScalarKind::UInt64)),
        (
            5,
            TypeShape::Record {
                identity: ConcreteTypeIdentity {
                    declaration: wire,
                    type_arguments: vec![],
                    const_arguments: vec![],
                    argument_order: vec![],
                },
                fields: [
                    ("first", 2),
                    ("count", 4),
                    ("descending", 3),
                    ("magnitude", 4),
                ]
                .into_iter()
                .map(|(name, id)| RenderedField {
                    name: name.into(),
                    wire_name: name.into(),
                    ty: TypeId(id),
                    optional: false,
                    visibility: Visibility::Private,
                    origin: OriginId(1),
                })
                .collect(),
            },
        ),
        (17, TypeShape::Range(TypeId(2))),
    ]
    .into_iter()
    .map(|(id, shape)| TypeNode {
        id: TypeId(id),
        origin: OriginId(1),
        shape,
        derives: vec![],
    })
    .collect();
    request.graph.roots = vec![TypeId(17)];
    let bindings = vec![RangeProtocolBindingV1 {
        range: TypeId(17),
        integer: TypeId(2),
        identity: ConcreteTypeIdentity {
            declaration: range_symbol.clone(),
            type_arguments: vec![TypeId(2)],
            const_arguments: vec![],
            argument_order: vec![crate::semantic::graph::NominalArgumentV1::Type],
        },
        wire: TypeId(5),
        to_wire: symbol("range_uint8_to_wire_v1", DeclarationKind::Function),
        from_wire: symbol("range_uint8_from_wire_v1", DeclarationKind::Function),
        to_wire_signature: to_signature,
        from_wire_signature: from_signature,
        contract: revision("range-protocol"),
        factory_revision: 1,
        helpers: vec![],
    }];
    let integers: Vec<_> = [
        ScalarKind::Int8,
        ScalarKind::Int16,
        ScalarKind::Int32,
        ScalarKind::Int64,
        ScalarKind::UInt8,
        ScalarKind::UInt16,
        ScalarKind::UInt32,
        ScalarKind::UInt64,
    ]
    .into_iter()
    .map(|kind| RangeIntegerDeclarationV1 {
        kind,
        declaration: symbol(&format!("{kind:?}"), DeclarationKind::BuiltinType),
    })
    .collect();
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &range_symbol,
        integer_declarations: &integers,
        approved_bindings: &bindings,
    };
    let range = validate_range_request_v1(&request, &context).unwrap();
    let prior = range.spent;
    assert!(prior > 0);
    let charged = Cell::new(0);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::from_structural_range(&range, &control).unwrap();
    assert_eq!(owner.performed(), prior);
    owner.work.count_units(&charged);
    assert!(std::ptr::eq(
        owner.range_inputs().unwrap().unwrap().request,
        &request
    ));
    owner.range_inputs().unwrap().unwrap();
    assert_eq!(owner.performed(), prior + charged.get());
    let mut checked = prepare_structural_target_type_view_with_work_v1(
        &request,
        &options,
        &validation,
        &mut owner,
    )
    .unwrap();
    checked
        .with_checked_graph(
            |graph, k| {
                let node = k
                    .find(&graph.request().graph.nodes, &TypeId(17), |n| &n.id)?
                    .ok_or(E::MissingReference)?;
                assert!(matches!(node.shape, TypeShape::Range(TypeId(2))));
                Ok::<_, E>(())
            },
            super::super::super::super::assembly::admission::source::mapped,
        )
        .unwrap();
    let spent = checked
        .with_work(|owner| {
            let spent = owner.performed();
            let attachment = owner.range_inputs()?.unwrap();
            assert!(std::ptr::eq(attachment.bindings, bindings.as_slice()));
            assert_eq!(owner.performed(), spent);
            Ok(spent)
        })
        .unwrap();
    drop(checked);
    assert_eq!(owner.performed(), spent);
    // inherit_spent changes performed but never calls the independent unit hook.
    // A duplicate import in preparation/traversal cannot hide in a new snapshot.
    assert_eq!(owner.performed(), prior + charged.get());
    let impostor = validation.clone();
    assert_eq!(
        code(
            prepare_structural_target_type_view_with_work_v1(
                &request, &options, &impostor, &mut owner
            )
            .map(drop)
        ),
        RenderRejectCode::ContractMismatch
    );
    assert_eq!(owner.performed(), prior + charged.get());
}
