//! Structural wire witnesses only; target bytes are synthetic span fixtures.
#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{graph::*, request::*, target_resource::*};
use support::*;

#[test]
fn fresh_reader_retains_every_scalar_distinction_without_original_graph_owners() {
    for kind in [
        ScalarKind::Bool,
        ScalarKind::Unit,
        ScalarKind::Never,
        ScalarKind::Int8,
        ScalarKind::Int16,
        ScalarKind::Int32,
        ScalarKind::Int64,
        ScalarKind::UInt8,
        ScalarKind::UInt16,
        ScalarKind::UInt32,
        ScalarKind::UInt64,
        ScalarKind::Float32,
        ScalarKind::Float64,
        ScalarKind::BigInt,
        ScalarKind::Decimal,
        ScalarKind::Scalar,
        ScalarKind::String,
        ScalarKind::Bytes,
        ScalarKind::Regex,
        ScalarKind::Duration,
        ScalarKind::Json,
    ] {
        let (resource, admission, bundle) = {
            let (mut request, types, projection) = fixture(None);
            request.graph.nodes[0].shape = TypeShape::Scalar(kind);
            let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
            let admission = admission(&resource, projection.binding, request.limits);
            (resource, admission, Bundle(types.rendered.files))
        };
        let reader = read_target_type_resource_v1(&resource.bytes, &admission, &bundle).unwrap();
        assert_eq!(
            reader.graph_node(TypeId(17)).unwrap().shape,
            TypeShape::Scalar(kind)
        );
    }
}

fn declaration(name: &str, kind: DeclarationKind) -> DeclarationBindingV1 {
    DeclarationBindingV1 {
        symbol: symbol(name, kind),
        origin: OriginId(1),
        body: DeclarationBodyV1::Type {
            type_parameters: vec![],
            const_parameters: vec![],
            codec_profile_parameters: vec![],
        },
    }
}
fn identity(declaration: &DeclarationBindingV1) -> ConcreteTypeIdentity {
    ConcreteTypeIdentity {
        declaration: declaration.symbol.clone(),
        type_arguments: vec![],
        const_arguments: vec![],
        argument_order: vec![],
    }
}
fn field() -> RenderedField {
    RenderedField {
        name: "item".into(),
        wire_name: "wire\"\\\n雪".into(),
        ty: TypeId(17),
        optional: false,
        visibility: Visibility::Private,
        origin: OriginId(1),
    }
}

#[test]
fn every_shape_runtime_token_and_opaque_role_survives_the_closed_resource() {
    let (mut request, types, mut projection) = fixture(None);
    let record = declaration("Record", DeclarationKind::Record);
    let enumeration = declaration("Enumeration", DeclarationKind::Enum);
    let union = declaration("Union", DeclarationKind::Union);
    let newtype = declaration("Newtype", DeclarationKind::Newtype);
    let resource_kind = symbol("ResourceKind", DeclarationKind::ResourceKind);
    projection.declarations = vec![
        record.clone(),
        enumeration.clone(),
        union.clone(),
        newtype.clone(),
        DeclarationBindingV1 {
            symbol: resource_kind.clone(),
            origin: OriginId(1),
            body: DeclarationBodyV1::IdentityOnly,
        },
    ];
    let scalar = TypeId(17);
    let integer = TypeId(18);
    let resource = TypeId(36);
    let mut shapes = vec![
        (18, TypeShape::Scalar(ScalarKind::UInt8)),
        (19, TypeShape::Tuple(vec![scalar, integer])),
        (
            20,
            TypeShape::Array {
                element: scalar,
                length: 3,
            },
        ),
        (21, TypeShape::List(scalar)),
        (
            22,
            TypeShape::Map {
                key: integer,
                value: scalar,
            },
        ),
        (23, TypeShape::Set(scalar)),
        (24, TypeShape::Option(scalar)),
        (25, TypeShape::Nullable(scalar)),
        (26, TypeShape::Presence(scalar)),
        (
            27,
            TypeShape::Result {
                ok: scalar,
                error: integer,
            },
        ),
        (
            28,
            TypeShape::Outcome {
                success: scalar,
                error: integer,
            },
        ),
        (29, TypeShape::Range(integer)),
        (
            30,
            TypeShape::Callable(Callable {
                mode: CallMode::Async,
                parameters: vec![Parameter {
                    ty: scalar,
                    ownership: Ownership::Value,
                }],
                returns: integer,
                return_ownership: ReturnOwnership::Value,
                effects: vec![],
            }),
        ),
        (
            31,
            TypeShape::Record {
                identity: identity(&record),
                fields: vec![field()],
            },
        ),
        (
            32,
            TypeShape::Enum {
                identity: identity(&enumeration),
                cases: vec![EnumCase {
                    name: "Case".into(),
                    wire_name: "wire雪".into(),
                    constructor_visibility: Visibility::Public,
                }],
            },
        ),
        (
            33,
            TypeShape::Union {
                identity: identity(&union),
                tag: "tag".into(),
                cases: vec![UnionCase {
                    name: "Case".into(),
                    tag: "selected".into(),
                    fields: vec![field()],
                    constructor_visibility: Visibility::Private,
                }],
            },
        ),
        (
            34,
            TypeShape::Newtype {
                identity: identity(&newtype),
                underlying: scalar,
            },
        ),
        (
            35,
            TypeShape::Task {
                success: scalar,
                error: integer,
            },
        ),
        (36, TypeShape::Resource(resource_kind)),
        (
            37,
            TypeShape::Stream {
                element: scalar,
                error: integer,
            },
        ),
        (
            38,
            TypeShape::Codec {
                value: scalar,
                profile: CodecProfile::PortableJsonV1,
            },
        ),
    ];
    for (index, kind) in [
        RuntimeTokenKind::Scope,
        RuntimeTokenKind::Grant,
        RuntimeTokenKind::Borrow,
    ]
    .into_iter()
    .enumerate()
    {
        shapes.push((
            40 + index as u32,
            TypeShape::RuntimeToken {
                kind,
                resource: Some(resource),
            },
        ));
    }
    for (index, role) in [
        OpaqueRole::Effect,
        OpaqueRole::Transition,
        OpaqueRole::Slot,
        OpaqueRole::View,
        OpaqueRole::EventBinding,
    ]
    .into_iter()
    .enumerate()
    {
        let declaration = declaration(&format!("Opaque{index}"), DeclarationKind::Library);
        shapes.push((
            50 + index as u32,
            TypeShape::LibraryOpaque {
                identity: identity(&declaration),
                role,
                arguments: vec![],
                representation_contract: revision("opaque"),
            },
        ));
        projection.declarations.push(declaration);
    }
    for (id, shape) in &shapes {
        request.graph.nodes.push(TypeNode {
            id: TypeId(*id),
            origin: OriginId(1),
            shape: shape.clone(),
            derives: vec![],
        });
    }
    for node in &request.graph.nodes {
        if let Some(identity) = node.shape.identity() {
            if !request
                .module_names
                .iter()
                .any(|mapping| mapping.module == identity.declaration.module)
            {
                request.module_names.push(ModuleName {
                    module: identity.declaration.module.clone(),
                    target: vec!["fixture".into()],
                });
            }
        }
    }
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
    let artifact = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(&artifact, projection.binding, request.limits.clone());
    drop(request);
    let reader =
        read_target_type_resource_v1(&artifact.bytes, &admission, &Bundle(types.rendered.files))
            .unwrap();
    for (id, shape) in shapes {
        assert_eq!(reader.graph_node(TypeId(id)).unwrap().shape, shape);
    }
}

#[test]
fn duplicate_roots_and_union_tag_payload_collisions_reject_as_graph_invalid() {
    let (mut request, types, projection) = fixture(None);
    request.graph.roots.push(TypeId(17));
    assert!(matches!(
        target_type_resource_v1(&request, &types, &projection),
        Err(TargetResourceReadErrorV1::GraphInvalid)
    ));
    let (mut request, types, mut projection) = fixture(None);
    let union = declaration("Union", DeclarationKind::Union);
    request.module_names.push(ModuleName {
        module: union.symbol.module.clone(),
        target: vec!["fixture".into()],
    });
    request.graph.nodes[0].shape = TypeShape::Union {
        identity: identity(&union),
        tag: "wire\"\\\n雪".into(),
        cases: vec![UnionCase {
            name: "Case".into(),
            tag: "selected".into(),
            fields: vec![field()],
            constructor_visibility: Visibility::Public,
        }],
    };
    projection.declarations.push(union);
    assert!(matches!(
        target_type_resource_v1(&request, &types, &projection),
        Err(TargetResourceReadErrorV1::GraphInvalid)
    ));
}
