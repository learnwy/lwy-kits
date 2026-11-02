//! Generated nominal fixture: original semantic fields, finite recursive references.
use crate::{fixture, support};
use lwy_codegen::semantic::{graph::*, request::*, target_types::*, validate::*};

pub fn inputs() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let (mut request, options, validation) = fixture::inputs();
    // This changed-boundary fixture does not replay the independently passed
    // eight-Range/scalar consumer. Keep the complete closure its nominal caller uses.
    request
        .graph
        .nodes
        .retain(|n| matches!(n.id.0, 17 | 100 | 7 | 81 | 24));
    request
        .graph
        .roots
        .retain(|id| matches!(id.0, 17 | 100 | 7 | 81 | 24));
    request.module_names.push(ModuleName {
        module: support::symbol("Patch", DeclarationKind::Record).module,
        target: vec![options.package.package.public_entry.clone()],
    });
    request.origins.entries.push(OriginEntry {
        id: OriginId(2),
        source: None,
        parents: vec![OriginId(1)],
        transform: OriginTransform::Specialization,
        symbol: None,
        instance: None,
        helper: None,
    });
    let field = |name: &str, wire: &str, ty, optional| RenderedField {
        name: name.into(),
        wire_name: wire.into(),
        ty: TypeId(ty),
        optional,
        visibility: Visibility::Public,
        origin: if name == "count" {
            OriginId(2)
        } else {
            OriginId(1)
        },
    };
    let identity = |name, kind| ConcreteTypeIdentity {
        declaration: support::symbol(name, kind),
        type_arguments: vec![],
        const_arguments: vec![],
    };
    for (id, shape) in [
        (700, TypeShape::Scalar(ScalarKind::Json)),
        (
            400,
            TypeShape::Record {
                identity: identity("Patch", DeclarationKind::Record),
                fields: vec![
                    field("count", "count", 7, false),
                    field("name", "display-name", 24, true),
                    field("payload", "payload", 700, true),
                ],
            },
        ),
        (
            410,
            TypeShape::Union {
                identity: identity("Tree", DeclarationKind::Union),
                tag: "kind".into(),
                cases: vec![
                    UnionCase {
                        name: "leaf".into(),
                        tag: "l".into(),
                        constructor_visibility: Visibility::Public,
                        fields: vec![field("value", "value", 7, false)],
                    },
                    UnionCase {
                        name: "branch".into(),
                        tag: "b".into(),
                        constructor_visibility: Visibility::Public,
                        fields: vec![field("children", "children", 411, false)],
                    },
                ],
            },
        ),
        (411, TypeShape::List(TypeId(410))),
        (
            420,
            TypeShape::Enum {
                identity: identity("ScalarKey", DeclarationKind::Enum),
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
                    EnumCase {
                        name: "private".into(),
                        wire_name: "private".into(),
                        constructor_visibility: Visibility::Private,
                    },
                ],
            },
        ),
        (
            430,
            TypeShape::Newtype {
                identity: identity("Hidden", DeclarationKind::Newtype),
                underlying: TypeId(7),
            },
        ),
        (
            440,
            TypeShape::Array {
                element: TypeId(7),
                length: 0,
            },
        ),
        (
            450,
            TypeShape::Record {
                identity: identity("ArrayHolder", DeclarationKind::Record),
                fields: vec![field("empty", "empty", 440, false)],
            },
        ),
        (
            461,
            TypeShape::Outcome {
                success: TypeId(7),
                error: TypeId(81),
            },
        ),
        (
            460,
            TypeShape::Record {
                identity: identity("SumHolder", DeclarationKind::Record),
                fields: vec![field("value", "value", 461, false)],
            },
        ),
        (471, TypeShape::Tuple(vec![TypeId(7), TypeId(7)])),
        (
            470,
            TypeShape::Record {
                identity: identity("PairHolder", DeclarationKind::Record),
                fields: vec![field("pair", "pair", 471, false)],
            },
        ),
    ] {
        request.graph.nodes.push(TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape,
            derives: vec![],
        });
        request.graph.roots.push(TypeId(id));
    }
    (request, options, validation)
}

pub fn export_if_selected(types: &TargetTypesV1) {
    let Some(destination) = std::env::var_os("LWY_SWIFT_NOMINAL_OUT") else {
        return;
    };
    let destination = std::path::PathBuf::from(destination);
    assert!(destination.is_absolute());
    for file in &types.rendered.files {
        let path = destination.join("generated").join(&file.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &file.bytes).unwrap();
    }
    // Actual returned symbols drive the external consumer, never a patched Types.swift.
    let mut consumer = include_str!("NominalConsumer.swift.in").to_owned();
    for (tag, id, role) in [
        ("PATCH", 400, ValueOperationRoleV1::Clone),
        ("TREE", 410, ValueOperationRoleV1::Clone),
        ("TREE_RELEASE", 410, ValueOperationRoleV1::Release),
    ] {
        let op = types
            .api
            .operations
            .iter()
            .find(|op| op.type_id == TypeId(id) && op.role == role)
            .unwrap();
        consumer = consumer.replace(&format!("@{tag}@"), &op.target.name);
    }
    for (tag, id, role, member) in [
        (
            "PATCH_COUNT",
            400,
            ValueOperationRoleV1::Project,
            Some("count"),
        ),
        (
            "PATCH_NAME_UPDATE",
            400,
            ValueOperationRoleV1::Update,
            Some("name"),
        ),
        (
            "TREE_MATCH_BRANCH",
            410,
            ValueOperationRoleV1::MatchView,
            Some("branch"),
        ),
        ("PATCH_VALIDATE", 400, ValueOperationRoleV1::Validate, None),
    ] {
        let op = types
            .api
            .operations
            .iter()
            .find(|op| {
                op.type_id == TypeId(id) && op.role == role && op.member.as_deref() == member
            })
            .unwrap();
        consumer = consumer.replace(&format!("@{tag}@"), &op.target.name);
    }
    assert!(!consumer.contains("@TREE") && !consumer.contains("@PATCH"));
    std::fs::create_dir_all(destination.join("consumer")).unwrap();
    std::fs::write(destination.join("consumer/Consumer.swift"), consumer).unwrap();
}

pub fn resource_inputs(
    request: &TypeEmissionRequest,
) -> lwy_codegen::semantic::target_resource::TargetResourceInputsV1 {
    use lwy_codegen::semantic::target_resource::*;
    let mut declarations: Vec<_> = request
        .graph
        .nodes
        .iter()
        .filter_map(|n| {
            let identity = match &n.shape {
                TypeShape::Record { identity, .. }
                | TypeShape::Enum { identity, .. }
                | TypeShape::Union { identity, .. }
                | TypeShape::Newtype { identity, .. } => identity,
                _ => return None,
            };
            Some(DeclarationBindingV1 {
                symbol: identity.declaration.clone(),
                origin: n.origin,
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            })
        })
        .collect();
    let presence = support::symbol("Presence", DeclarationKind::BuiltinType);
    declarations.push(DeclarationBindingV1 {
        symbol: presence.clone(),
        origin: OriginId(1),
        body: DeclarationBodyV1::Type {
            type_parameters: vec![TypeParameterDecl {
                name: "T".into(),
                bounds: vec![],
            }],
            const_parameters: vec![],
            codec_profile_parameters: vec![],
        },
    });
    let support_types = [24, 700]
        .into_iter()
        .map(|id| {
            let child = TargetTypeRefV1::Graph(TypeId(id));
            SupportTypeDefinitionV1 {
                reference: TargetTypeRefV1::Library {
                    declaration: presence.clone(),
                    arguments: vec![child.clone()],
                },
                origin: OriginId(1),
                derives: vec![],
                shape: SupportTypeShapeV1::Presence(child),
            }
        })
        .collect();
    TargetResourceInputsV1 {
        declarations,
        support_types,
    }
}
