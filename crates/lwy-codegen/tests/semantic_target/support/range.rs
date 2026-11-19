use super::*;
use lwy_codegen::semantic::range_protocol::*;
fn named(symbol: &RenderSymbolId, args: Vec<DeclArgument>) -> DeclType {
    DeclType::Named {
        symbol: symbol.clone(),
        args,
    }
}
fn signature(parameters: Vec<DeclType>, returns: DeclType) -> DeclSignature {
    DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: parameters
            .into_iter()
            .enumerate()
            .map(|(index, ty)| ParameterDecl {
                name: format!("p{index}"),
                ty,
                ownership: Ownership::Value,
            })
            .collect(),
        returns,
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
pub fn range_fixture() -> (
    TypeEmissionRequest,
    TargetTypesV1,
    TargetResourceProjectionV1,
    RenderSymbolId,
    Vec<RangeIntegerDeclarationV1>,
) {
    range_fixture_for(ScalarKind::UInt8)
}
pub fn range_fixture_for(
    kind: ScalarKind,
) -> (
    TypeEmissionRequest,
    TargetTypesV1,
    TargetResourceProjectionV1,
    RenderSymbolId,
    Vec<RangeIntegerDeclarationV1>,
) {
    let (mut request, mut types, mut projection) = fixture(None);
    let range = symbol("Range", DeclarationKind::BuiltinType);
    let wire = symbol(&format!("RangeWire{kind:?}V1"), DeclarationKind::Record);
    let result = symbol("Result", DeclarationKind::BuiltinType);
    let uint8 = symbol(&format!("{kind:?}"), DeclarationKind::BuiltinType);
    let boolean = symbol("Bool", DeclarationKind::BuiltinType);
    let uint64 = symbol("UInt64", DeclarationKind::BuiltinType);
    let string = symbol("String", DeclarationKind::BuiltinType);
    let encode_error = symbol("EncodeError", DeclarationKind::Enum);
    let decode_error = symbol("DecodeError", DeclarationKind::Enum);
    let range_type = named(&range, vec![DeclArgument::Type(named(&uint8, vec![]))]);
    let wire_type = named(&wire, vec![]);
    let to_signature = signature(
        vec![range_type.clone()],
        named(
            &result,
            vec![
                DeclArgument::Type(wire_type.clone()),
                DeclArgument::Type(named(&encode_error, vec![])),
            ],
        ),
    );
    let from_signature = signature(
        vec![wire_type],
        named(
            &result,
            vec![
                DeclArgument::Type(range_type.clone()),
                DeclArgument::Type(named(&decode_error, vec![])),
            ],
        ),
    );
    let spelling = format!("{kind:?}").to_ascii_lowercase();
    let to_wire = symbol(
        &format!("range_{spelling}_to_wire_v1"),
        DeclarationKind::Function,
    );
    let from_wire = symbol(
        &format!("range_{spelling}_from_wire_v1"),
        DeclarationKind::Function,
    );
    let helper_revision = revision("fixture-range-semantic2");
    let requirement = HelperRequirement {
        contract_id: "fixture-range".into(),
        revision: helper_revision.clone(),
        symbols: vec!["debug".into(), "equal".into(), "hash".into()],
    };
    let signatures = [
        (
            "debug",
            signature(vec![range_type.clone()], named(&string, vec![])),
        ),
        (
            "equal",
            signature(
                vec![range_type.clone(), range_type.clone()],
                named(&boolean, vec![]),
            ),
        ),
        (
            "hash",
            signature(
                vec![range_type, named(&uint64, vec![])],
                named(&uint64, vec![]),
            ),
        ),
    ];
    request.helper_contracts = vec![HelperContract {
        id: requirement.contract_id.clone(),
        revision: helper_revision.clone(),
        public_entry: "fixture/range".into(),
        symbols: signatures
            .iter()
            .map(|(id, signature)| HelperSymbol {
                id: (*id).into(),
                signature: signature.clone(),
                abi: None,
            })
            .collect(),
        algorithm_revision: revision("fixture-range-algorithm"),
        data_revisions: vec![],
        catalogue_leaves: vec!["fixture/range".into()],
        transitive: vec![],
    }];
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(2),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::UInt8),
            derives: vec![],
        },
        TypeNode {
            id: TypeId(3),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![],
        },
        TypeNode {
            id: TypeId(4),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::UInt64),
            derives: vec![],
        },
        TypeNode {
            id: TypeId(5),
            origin: OriginId(1),
            shape: TypeShape::Record {
                identity: ConcreteTypeIdentity {
                    declaration: wire.clone(),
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
            derives: vec![],
        },
        TypeNode {
            id: TypeId(17),
            origin: OriginId(1),
            shape: TypeShape::Range(TypeId(2)),
            derives: ["Eq", "Hash", "Debug", "StateData"]
                .into_iter()
                .map(|protocol| Derive {
                    protocol: protocol.into(),
                    codec_profile: None,
                })
                .collect(),
        },
    ];
    request.module_names = vec![ModuleName {
        module: range.module.clone(),
        target: vec!["fixture".into()],
    }];
    request.graph.nodes[0].shape = TypeShape::Scalar(kind);
    projection.type_map = request
        .graph
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| TypeMapEntryV1 {
            type_id: node.id,
            definition: DefinitionIdV1(index as u32),
        })
        .collect();
    projection.definitions = request
        .graph
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| DefinitionV1 {
            id: DefinitionIdV1(index as u32),
            body: DefinitionBodyV1::RequestNode { type_id: node.id },
        })
        .collect();
    projection.operation_links[0].definition = DefinitionIdV1(4);
    let binding = RangeProtocolBindingV1 {
        range: TypeId(17),
        integer: TypeId(2),
        identity: ConcreteTypeIdentity {
            declaration: range.clone(),
            type_arguments: vec![TypeId(2)],
            const_arguments: vec![],
            argument_order: vec![NominalArgumentV1::Type],
        },
        wire: TypeId(5),
        to_wire: to_wire.clone(),
        from_wire: from_wire.clone(),
        to_wire_signature: to_signature.clone(),
        from_wire_signature: from_signature.clone(),
        contract: revision("fixture-range-protocol"),
        factory_revision: 1,
        helpers: vec![requirement.clone()],
    };
    let mut declarations = vec![
        (range.clone(), 1),
        (wire, 0),
        (result, 2),
        (uint8, 0),
        (boolean, 0),
        (uint64, 0),
        (string, 0),
        (encode_error, 0),
        (decode_error, 0),
    ];
    let mut seen = std::collections::BTreeSet::new();
    declarations.retain(|(symbol, _)| seen.insert(symbol.clone()));
    let integers = [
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
    .map(|kind| {
        let declaration = symbol(&format!("{kind:?}"), DeclarationKind::BuiltinType);
        if !declarations.iter().any(|(old, _)| old == &declaration) {
            declarations.push((declaration.clone(), 0));
        }
        RangeIntegerDeclarationV1 { kind, declaration }
    })
    .collect();
    projection.declarations = declarations
        .into_iter()
        .map(|(symbol, arity)| DeclarationBindingV1 {
            symbol,
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: (0..arity)
                    .map(|index| TypeParameterDecl {
                        name: format!("T{index}"),
                        bounds: vec![],
                    })
                    .collect(),
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        })
        .collect();
    for (symbol, signature) in [(to_wire, to_signature), (from_wire, from_signature)] {
        projection.declarations.push(DeclarationBindingV1 {
            symbol,
            origin: OriginId(1),
            body: DeclarationBodyV1::Callable { signature },
        });
    }
    for (id, signature) in &signatures {
        projection.declarations.push(DeclarationBindingV1 {
            symbol: symbol(id, DeclarationKind::Function),
            origin: OriginId(1),
            body: DeclarationBodyV1::Callable {
                signature: signature.clone(),
            },
        });
        projection.helper_imports.push(HelperImportV1 {
            key: HelperKeyV1 {
                contract_id: requirement.contract_id.clone(),
                revision: helper_revision.clone(),
                symbol: (*id).into(),
            },
            declaration: signature.clone(),
            abi: None,
            convention: TargetConventionV1::Leaf,
            package: package(),
            public_entry: "fixture/range".into(),
            module: vec!["fixture".into()],
            name: format!("range_{id}"),
        });
    }
    types.rendered.helper_requirements = vec![requirement.clone()];
    let mut operations = Vec::new();
    for (role, name) in [
        (RangeOperationRoleV1::Debug, "rangeDebug"),
        (RangeOperationRoleV1::Equal, "rangeEqual"),
        (RangeOperationRoleV1::HashContribution, "rangeHash"),
    ] {
        let bytes = format!("function {name}() {{ return false; }}\n").into_bytes();
        let file = &mut types.rendered.files[0];
        let start = file.bytes.len() as u64;
        file.bytes.extend_from_slice(&bytes);
        file.content = digest(&file.bytes);
        let target = EmittedSymbol {
            module: vec!["fixture".into()],
            name: name.into(),
            artifact: file.path.clone(),
        };
        projection.symbol_bindings.push(SymbolBindingV1 {
            target: target.clone(),
            declaration_start: start,
            declaration_end: file.bytes.len() as u64,
            origin: OriginId(1),
            helpers: projection
                .helper_imports
                .iter()
                .map(|import| import.key.clone())
                .collect(),
        });
        operations.push(RangeOperationV1 {
            role,
            codec_identity: None,
            target,
            helper_requirements: vec![requirement.clone()],
        });
    }
    let api = RangeModuleApiV1 {
        ranges: vec![RangeTypeApiV1 {
            range: TypeId(17),
            identity: binding.identity.clone(),
            protocol: binding.contract.clone(),
            operations,
        }],
    };
    let path = "lwy.range.module.v1.json";
    types
        .rendered
        .files
        .push(range_module_artifact_v1(&api, path, &request.limits).unwrap());
    projection.range_bindings = vec![binding];
    projection.range_companion = Some(path.into());
    (request, types, projection, range, integers)
}
