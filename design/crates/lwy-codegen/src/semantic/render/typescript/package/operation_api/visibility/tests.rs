use super::*;
use crate::semantic::render::typescript::support::test_support::{Continue, frame};
use crate::semantic::render::typescript::text::tests::request;
use crate::semantic::{render_control::*, target_resource::SourceTargetWorkV1};

fn nominal() -> ConcreteTypeIdentity {
    ConcreteTypeIdentity {
        declaration: frame(),
        type_arguments: vec![],
        const_arguments: vec![],
        argument_order: vec![],
    }
}

#[test]
fn private_case_visibility_uses_semantic_names_and_private_payload_fields() {
    let mut request = request();
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(1),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Enum {
                identity: nominal(),
                cases: vec![
                    EnumCase {
                        name: "hidden".into(),
                        wire_name: "open".into(),
                        constructor_visibility: Visibility::Private,
                    },
                    EnumCase {
                        name: "open".into(),
                        wire_name: "hidden".into(),
                        constructor_visibility: Visibility::Public,
                    },
                ],
            },
        },
        TypeNode {
            id: TypeId(2),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Union {
                identity: nominal(),
                tag: "tag".into(),
                cases: vec![UnionCase {
                    name: "payload".into(),
                    tag: "transport".into(),
                    constructor_visibility: Visibility::Public,
                    fields: vec![RenderedField {
                        name: "secret".into(),
                        wire_name: "visible".into(),
                        ty: TypeId(1),
                        optional: false,
                        visibility: Visibility::Private,
                        origin: OriginId(1),
                    }],
                }],
            },
        },
    ];
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    for (id, member, expected) in [
        (1, "hidden", TargetVisibilityV1::OwnerModule),
        (1, "open", TargetVisibilityV1::Public),
        (2, "payload", TargetVisibilityV1::OwnerModule),
    ] {
        let actual = owner
            .with_wire(
                &request,
                |k| {
                    operation(
                        &request,
                        TypeId(id),
                        ValueOperationRoleV1::CaseMake,
                        Some(member),
                        k,
                    )
                },
                crate::semantic::render::typescript::package::core::model::rejected,
            )
            .unwrap();
        assert_eq!(actual, expected);
    }
}

#[test]
fn wire_spelling_cannot_create_a_missing_semantic_constructor() {
    let mut request = request();
    request.graph.nodes.push(TypeNode {
        id: TypeId(1),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::Enum {
            identity: nominal(),
            cases: vec![EnumCase {
                name: "semantic".into(),
                wire_name: "transport".into(),
                constructor_visibility: Visibility::Public,
            }],
        },
    });
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let actual = owner.with_wire(
        &request,
        |k| {
            // The real constructor is a positive control; choosing its serialized
            // spelling is a distinct missing semantic member, even at equal arity.
            assert_eq!(
                operation(
                    &request,
                    TypeId(1),
                    ValueOperationRoleV1::CaseMake,
                    Some("semantic"),
                    k
                )?,
                TargetVisibilityV1::Public
            );
            operation(
                &request,
                TypeId(1),
                ValueOperationRoleV1::CaseMake,
                Some("transport"),
                k,
            )
        },
        crate::semantic::render::typescript::package::core::model::rejected,
    );
    assert!(matches!(actual, Err(SourceTypeRenderErrorV1::Rejected(_))));
}
