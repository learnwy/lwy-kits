//! Synthetic full Library bodies, including productive recursion and a Graph alias.
use super::semantic::{graph::*, request::*, target_resource::*, target_types::*, validate::*};
use super::{fixture, support};

pub fn inputs() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
    TargetResourceInputsV1,
) {
    let (mut request, options, validation) = fixture::inputs();
    request
        .graph
        .nodes
        .retain(|n| matches!(n.id.0, 17 | 100 | 7 | 81));
    request
        .graph
        .roots
        .retain(|id| matches!(id.0, 17 | 100 | 7 | 81));
    let mirror = support::symbol("Mirror", DeclarationKind::Record);
    request.module_names.push(ModuleName {
        module: mirror.module.clone(),
        target: vec![options.package.package.public_entry.clone()],
    });
    request.graph.nodes.push(TypeNode {
        id: TypeId(400),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::Record {
            identity: ConcreteTypeIdentity {
                declaration: mirror.clone(),
                type_arguments: vec![],
                const_arguments: vec![],
                argument_order: vec![],
            },
            fields: vec![RenderedField {
                name: "value".into(),
                wire_name: "value".into(),
                ty: TypeId(7),
                optional: false,
                visibility: Visibility::Public,
                origin: OriginId(1),
            }],
        },
    });
    request.graph.roots.push(TypeId(400));
    request.graph.nodes.push(TypeNode {
        id: TypeId(471),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::Tuple(vec![TypeId(7), TypeId(7)]),
    });
    request.graph.roots.push(TypeId(471));
    let pair_holder = support::symbol("LibraryPairHolder", DeclarationKind::Record);
    let record = support::symbol("LibraryRecord", DeclarationKind::Record);
    let tree = support::symbol("LibraryTree", DeclarationKind::Union);
    let list = support::symbol("List", DeclarationKind::BuiltinType);
    let enumeration = support::symbol("LibraryEnum", DeclarationKind::Enum);
    let hidden = support::symbol("LibraryHidden", DeclarationKind::Newtype);
    let presence = support::symbol("Presence", DeclarationKind::BuiltinType);
    let mut foreign = mirror.clone();
    foreign.module.package.source = Digest("9".repeat(64));
    let concrete = |declaration: &RenderSymbolId| TargetTypeRefV1::Library {
        declaration: declaration.clone(),
        arguments: vec![],
    };
    let tree_ref = concrete(&tree);
    let list_ref = TargetTypeRefV1::Library {
        declaration: list.clone(),
        arguments: vec![tree_ref.clone()],
    };
    let presence_ref = TargetTypeRefV1::Library {
        declaration: presence.clone(),
        arguments: vec![TargetTypeRefV1::Graph(TypeId(81))],
    };
    let identity = |declaration: &RenderSymbolId| ProjectedIdentityV1 {
        declaration: declaration.clone(),
        type_arguments: vec![],
        const_arguments: vec![],
        argument_order: vec![],
    };
    let field = |name: &str, ty, optional| ProjectedFieldV1 {
        name: name.into(),
        wire_name: name.into(),
        ty,
        optional,
        visibility: Visibility::Public,
        origin: OriginId(1),
    };
    let bodies = vec![
        (
            concrete(&record),
            SupportTypeShapeV1::Record {
                identity: identity(&record),
                fields: vec![
                    field("value", TargetTypeRefV1::Graph(TypeId(7)), false),
                    field("name", TargetTypeRefV1::Graph(TypeId(81)), true),
                ],
            },
        ),
        (
            tree_ref.clone(),
            SupportTypeShapeV1::Union {
                identity: identity(&tree),
                tag: "kind".into(),
                cases: vec![
                    ProjectedUnionCaseV1 {
                        name: "leaf".into(),
                        tag: "l".into(),
                        constructor_visibility: Visibility::Public,
                        fields: vec![field("value", TargetTypeRefV1::Graph(TypeId(7)), false)],
                    },
                    ProjectedUnionCaseV1 {
                        name: "branch".into(),
                        tag: "b".into(),
                        constructor_visibility: Visibility::Public,
                        fields: vec![field("children", list_ref.clone(), false)],
                    },
                ],
            },
        ),
        (list_ref, SupportTypeShapeV1::List(tree_ref)),
        (
            concrete(&enumeration),
            SupportTypeShapeV1::Enum {
                identity: identity(&enumeration),
                cases: vec![
                    EnumCase {
                        name: "composed".into(),
                        wire_name: "é".into(),
                        constructor_visibility: Visibility::Public,
                    },
                    EnumCase {
                        name: "decomposed".into(),
                        wire_name: "e\u{301}".into(),
                        constructor_visibility: Visibility::Public,
                    },
                ],
            },
        ),
        (
            concrete(&hidden),
            SupportTypeShapeV1::Newtype {
                identity: identity(&hidden),
                underlying: TargetTypeRefV1::Graph(TypeId(7)),
            },
        ),
        (
            presence_ref,
            SupportTypeShapeV1::Presence(TargetTypeRefV1::Graph(TypeId(81))),
        ),
        (
            concrete(&mirror),
            SupportTypeShapeV1::Record {
                identity: identity(&mirror),
                fields: vec![field("value", TargetTypeRefV1::Graph(TypeId(7)), false)],
            },
        ),
    ];
    let mut bodies = bodies;
    bodies.push((
        concrete(&foreign),
        SupportTypeShapeV1::Record {
            identity: identity(&foreign),
            fields: vec![field("value", TargetTypeRefV1::Graph(TypeId(7)), false)],
        },
    ));
    let mut declarations = Vec::new();
    bodies.push((
        concrete(&pair_holder),
        SupportTypeShapeV1::Record {
            identity: identity(&pair_holder),
            fields: vec![field("pair", TargetTypeRefV1::Graph(TypeId(471)), false)],
        },
    ));
    for (symbol, generic) in [
        (mirror, false),
        (record, false),
        (tree, false),
        (list, true),
        (enumeration, false),
        (hidden, false),
        (presence, true),
        (foreign, false),
        (pair_holder, false),
    ] {
        declarations.push(DeclarationBindingV1 {
            symbol,
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: if generic {
                    vec![TypeParameterDecl {
                        name: "T".into(),
                        bounds: vec![],
                    }]
                } else {
                    vec![]
                },
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        });
    }
    let support_types = bodies
        .into_iter()
        .map(|(reference, shape)| SupportTypeDefinitionV1 {
            reference,
            shape,
            origin: OriginId(1),
            derives: vec![],
        })
        .collect();
    (
        request,
        options,
        validation,
        TargetResourceInputsV1 {
            declarations,
            support_types,
        },
    )
}

pub fn export_if_selected(types: &TargetTypesV1) {
    let Some(destination) = std::env::var_os("LWY_SWIFT_LIBRARY_OUT") else {
        return;
    };
    let destination = std::path::PathBuf::from(destination);
    assert!(destination.is_absolute());
    for file in &types.rendered.files {
        let path = destination.join("generated").join(&file.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &file.bytes).unwrap();
    }
    let project = types
        .api
        .operations
        .iter()
        .find(|op| {
            op.type_id == TypeId(400)
                && op.role == ValueOperationRoleV1::Project
                && op.member.as_deref() == Some("value")
        })
        .unwrap();
    let consumer =
        include_str!("LibraryConsumer.swift.in").replace("@MIRROR_VALUE@", &project.target.name);
    assert!(!consumer.contains("@MIRROR"));
    std::fs::create_dir_all(destination.join("consumer")).unwrap();
    std::fs::write(destination.join("consumer/Consumer.swift"), consumer).unwrap();
}
