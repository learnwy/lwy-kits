mod support;
use lwy_codegen::semantic::{codec_plan::*, graph::*, validate::*};
use support::*;

#[test]
fn external_consumer_projects_productive_generic_recursion_without_a_compiler() {
    let r = tree();
    let v = validate_request(&r).unwrap();
    let plan = &v.codec_plans()[0];
    assert_eq!(
        v.node(TypeId(2))
            .unwrap()
            .shape
            .identity()
            .unwrap()
            .type_arguments,
        vec![TypeId(1)]
    );
    let SchemaNode::Union { cases, .. } = &plan.schema.definitions[&plan.schema.root] else {
        panic!("union schema");
    };
    let branch = cases.iter().find(|c| c.tag == "branch").unwrap();
    let SchemaNode::Array { element, length } = &plan.schema.definitions[&branch.payload[0].child]
    else {
        panic!("list schema");
    };
    assert_eq!(*element, plan.schema.root);
    assert_eq!(*length, None);
    assert!(
        plan.schema
            .definitions
            .values()
            .any(|n| *n == SchemaNode::Scalar(ScalarKind::Decimal))
    );
    assert_eq!(r.graph.aliases[0].target, v.node(TypeId(2)).unwrap().id);
}
#[test]
fn optional_nullable_json_and_required_presence_keep_distinct_schema_shapes() {
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::String)),
            node(2, TypeShape::Nullable(TypeId(1))),
            node(3, TypeShape::Scalar(ScalarKind::Json)),
            node(4, TypeShape::Presence(TypeId(1))),
            node(
                5,
                TypeShape::Record {
                    identity: identity("Patch", DeclarationKind::Record),
                    fields: vec![
                        field("name", 2, true),
                        field("json", 3, true),
                        field("required", 4, false),
                    ],
                },
            ),
        ],
        5,
    );
    r.codecs.push(codec(5));
    let v = validate_request(&r).unwrap();
    let schema = &v.codec_plans()[0].schema;
    let SchemaNode::Record { fields, .. } = &schema.definitions[&schema.root] else {
        panic!("record");
    };
    let name = fields.iter().find(|f| f.wire_name == "name").unwrap();
    assert_eq!(name.presence, FieldPresence::Optional);
    assert!(matches!(
        schema.definitions[&name.child],
        SchemaNode::Nullable(_)
    ));
    let json = fields.iter().find(|f| f.wire_name == "json").unwrap();
    assert_eq!(json.presence, FieldPresence::Optional);
    assert_eq!(
        schema.definitions[&json.child],
        SchemaNode::Scalar(ScalarKind::Json)
    );
    let required = fields.iter().find(|f| f.wire_name == "required").unwrap();
    assert_eq!(required.presence, FieldPresence::Required);
    assert!(matches!(
        schema.definitions[&required.child],
        SchemaNode::Presence(_)
    ));
    if let TypeShape::Record { fields, .. } = &mut r.graph.nodes[4].shape {
        fields[0].ty = TypeId(4);
    }
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Presence
    );
}
#[test]
fn unproductive_cycle_rejects_but_zero_array_and_function_bases_are_inhabited() {
    let mut r = request(
        vec![node(
            1,
            TypeShape::Record {
                identity: identity("Bad", DeclarationKind::Record),
                fields: vec![field("next", 1, false)],
            },
        )],
        1,
    );
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Unproductive
    );
    r.graph.nodes.push(node(
        2,
        TypeShape::Array {
            element: TypeId(1),
            length: 0,
        },
    ));
    if let TypeShape::Record { fields, .. } = &mut r.graph.nodes[0].shape {
        fields[0].ty = TypeId(2);
    }
    validate_request(&r).unwrap();
    r.graph.nodes[1].shape = TypeShape::Callable(callable());
    validate_request(&r).unwrap();
}
#[test]
fn cycle_cannot_change_the_same_declarations_concrete_arguments() {
    let mut a = identity("Node", DeclarationKind::Record);
    a.type_arguments.push(TypeId(1));
    a.argument_order = vec![NominalArgumentV1::Type];
    let mut b = a.clone();
    b.type_arguments = vec![TypeId(2)];
    let r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::String)),
            node(2, TypeShape::Scalar(ScalarKind::Bool)),
            node(
                3,
                TypeShape::Record {
                    identity: a,
                    fields: vec![field("next", 5, false)],
                },
            ),
            node(
                4,
                TypeShape::Record {
                    identity: b,
                    fields: vec![field("next", 6, false)],
                },
            ),
            node(5, TypeShape::List(TypeId(4))),
            node(6, TypeShape::List(TypeId(3))),
        ],
        3,
    );
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::ExpansiveRecursion
    );
}
#[test]
fn all_non_codec_shapes_are_real_type_nodes_and_opaque_admission_is_explicit() {
    let mut r = request(vec![node(1, TypeShape::Scalar(ScalarKind::Int32))], 1);
    let shapes = vec![
        TypeShape::Tuple(vec![TypeId(1)]),
        TypeShape::Array {
            element: TypeId(1),
            length: u64::MAX,
        },
        TypeShape::List(TypeId(1)),
        TypeShape::Map {
            key: TypeId(1),
            value: TypeId(1),
        },
        TypeShape::Set(TypeId(1)),
        TypeShape::Option(TypeId(1)),
        TypeShape::Nullable(TypeId(1)),
        TypeShape::Presence(TypeId(1)),
        TypeShape::Result {
            ok: TypeId(1),
            error: TypeId(1),
        },
        TypeShape::Outcome {
            success: TypeId(1),
            error: TypeId(1),
        },
        TypeShape::Range(TypeId(1)),
        TypeShape::Callable(callable()),
        TypeShape::Task {
            success: TypeId(1),
            error: TypeId(1),
        },
        TypeShape::Resource(symbol("File", DeclarationKind::ResourceKind)),
        TypeShape::Stream {
            element: TypeId(1),
            error: TypeId(1),
        },
        TypeShape::RuntimeToken {
            kind: RuntimeTokenKind::Grant,
            resource: None,
        },
        TypeShape::Codec {
            value: TypeId(1),
            profile: CodecProfile::PortableJsonV1,
        },
    ];
    for (i, shape) in shapes.into_iter().enumerate() {
        r.graph.nodes.push(node(i as u32 + 2, shape));
    }
    validate_request(&r).unwrap();
    let id = identity("View", DeclarationKind::Record);
    r.graph.nodes.push(node(
        50,
        TypeShape::LibraryOpaque {
            identity: id.clone(),
            role: OpaqueRole::View,
            arguments: vec![],
            representation_contract: revision(),
        },
    ));
    assert_eq!(
        validate_request(&r).unwrap_err().code,
        RenderRejectCode::ContractMismatch
    );
    let mut context = RenderValidationContext {
        semantics: revision(),
        opaque_declarations: vec![OpaqueDeclaration {
            declaration: id.declaration,
            role: OpaqueRole::View,
            type_arity: 0,
            const_arity: 0,
            representation_contract: revision(),
        }],
    };
    validate_request_with_context(&r, &context).unwrap();
    context.semantics.patch += 1;
    assert_eq!(
        validate_request_with_context(&r, &context)
            .unwrap_err()
            .code,
        RenderRejectCode::ContractMismatch
    );
}
