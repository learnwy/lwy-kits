mod support;
use lwy_codegen::semantic::{codec_plan::*, graph::*, legacy, request::*, validate::*};
use support::*;
#[test]
fn private_newtype_needs_distinct_module_owned_authored_conversions() {
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::String)),
            node(
                2,
                TypeShape::Newtype {
                    identity: identity("UserId", DeclarationKind::Newtype),
                    underlying: TypeId(1),
                },
            ),
        ],
        2,
    );
    r.codecs.push(codec(2));
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Conversion
    );
    let conversion = NewtypeConversion {
        ty: TypeId(2),
        to_wire: symbol("encode_id", DeclarationKind::Function),
        from_wire: symbol("validate_id", DeclarationKind::Function),
    };
    r.codecs[0].newtype_conversions.push(conversion.clone());
    let v = validate_request(&r).unwrap();
    assert_eq!(v.codec_plans()[0].newtype_conversions, vec![conversion]);
    assert!(matches!(
        v.codec_plans()[0].schema.definitions[&v.codec_plans()[0].schema.root],
        SchemaNode::Newtype { .. }
    ));
    r.codecs[0].newtype_conversions[0].from_wire.module.path = vec!["foreign".into()];
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Conversion
    );
}
#[test]
fn executable_regex_and_affine_values_are_types_but_not_serializable() {
    let shapes = vec![
        TypeShape::Callable(callable()),
        TypeShape::Scalar(ScalarKind::Regex),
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
            kind: RuntimeTokenKind::Scope,
            resource: None,
        },
        TypeShape::Codec {
            value: TypeId(1),
            profile: CodecProfile::PortableJsonV1,
        },
    ];
    for shape in shapes {
        let mut r = request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::Unit)),
                node(2, shape),
                node(3, TypeShape::List(TypeId(2))),
            ],
            3,
        );
        validate_request(&r).unwrap();
        r.codecs.push(codec(3));
        assert_eq!(
            validate_request(&r).unwrap_err().code,
            RenderRejectCode::UnsupportedCodec
        );
    }
}
#[test]
fn selected_wire_shapes_have_finite_resolved_descriptors_and_exact_map_projection() {
    let shapes = vec![
        TypeShape::Tuple(vec![TypeId(1), TypeId(2)]),
        TypeShape::Array {
            element: TypeId(1),
            length: 0,
        },
        TypeShape::List(TypeId(1)),
        TypeShape::Map {
            key: TypeId(1),
            value: TypeId(2),
        },
        TypeShape::Map {
            key: TypeId(2),
            value: TypeId(1),
        },
        TypeShape::Set(TypeId(1)),
        TypeShape::Option(TypeId(1)),
        TypeShape::Nullable(TypeId(1)),
        TypeShape::Presence(TypeId(1)),
        TypeShape::Result {
            ok: TypeId(1),
            error: TypeId(2),
        },
        TypeShape::Outcome {
            success: TypeId(1),
            error: TypeId(2),
        },
        TypeShape::Enum {
            identity: identity("Color", DeclarationKind::Enum),
            cases: vec![EnumCase {
                name: "red".into(),
                wire_name: "red".into(),
                constructor_visibility: Visibility::Public,
            }],
        },
    ];
    for shape in shapes {
        let mut r = request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::String)),
                node(2, TypeShape::Scalar(ScalarKind::UInt64)),
                node(3, shape),
            ],
            3,
        );
        r.codecs.push(codec(3));
        let v = validate_request(&r).unwrap();
        let p = &v.codec_plans()[0];
        match (
            &r.graph.nodes[2].shape,
            &p.schema.definitions[&p.schema.root],
        ) {
            (TypeShape::Map { key, .. }, SchemaNode::Map { representation, .. }) => assert_eq!(
                *representation,
                if *key == TypeId(1) {
                    MapRepresentation::StringObject
                } else {
                    MapRepresentation::EntryArray
                }
            ),
            (
                TypeShape::Array { length, .. },
                SchemaNode::Array {
                    length: wire_length,
                    ..
                },
            ) => assert_eq!(Some(*length), *wire_length),
            _ => {}
        }
        assert!(
            p.schema
                .definitions
                .values()
                .all(|s| !matches!(s, SchemaNode::Scalar(ScalarKind::Regex)))
        );
    }
}
#[test]
fn legacy_lanes_reject_new_exact_or_recursive_or_ambiguous_shapes() {
    for profile in [CodecProfile::LegacyDeclV1, CodecProfile::CheckedLegacyV1] {
        let mut r = tree();
        r.codecs[0].identity.profile = profile;
        assert_eq!(
            validate_request(&r).unwrap_err().issue,
            ValidationIssue::LossyLegacy
        );
        let mut r = request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::String)),
                node(2, TypeShape::Nullable(TypeId(1))),
                node(
                    3,
                    TypeShape::Record {
                        identity: identity("Patch", DeclarationKind::Record),
                        fields: vec![field("name", 2, true)],
                    },
                ),
            ],
            3,
        );
        r.codecs.push(codec(3));
        r.codecs[0].identity.profile = profile;
        assert_eq!(
            validate_request(&r).unwrap_err().issue,
            ValidationIssue::LossyLegacy
        );
    }
    for scalar in [
        ScalarKind::Decimal,
        ScalarKind::Int64,
        ScalarKind::UInt64,
        ScalarKind::Json,
    ] {
        let r = request(vec![node(1, TypeShape::Scalar(scalar))], 1);
        assert_eq!(
            legacy::declarations(&validate_request(&r).unwrap())
                .unwrap_err()
                .issue,
            ValidationIssue::LossyLegacy
        );
    }
}
#[test]
fn nominal_phantom_arguments_do_not_become_codec_payloads() {
    let mut id = identity("Phantom", DeclarationKind::Enum);
    id.type_arguments.push(TypeId(2));
    id.argument_order = vec![NominalArgumentV1::Type];
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Unit)),
            node(2, TypeShape::Callable(callable())),
            node(
                3,
                TypeShape::Enum {
                    identity: id,
                    cases: vec![EnumCase {
                        name: "only".into(),
                        wire_name: "only".into(),
                        constructor_visibility: Visibility::Public,
                    }],
                },
            ),
        ],
        3,
    );
    r.codecs.push(codec(3));
    let v = validate_request(&r).unwrap();
    assert!(
        v.codec_plans()[0]
            .schema
            .definitions
            .values()
            .all(|n| matches!(n, SchemaNode::Enum { .. }))
    );
}

#[test]
fn phantom_derives_do_not_require_capabilities_of_non_payload_arguments() {
    let mut id = identity("Phantom", DeclarationKind::Enum);
    id.type_arguments.push(TypeId(2));
    id.argument_order = vec![NominalArgumentV1::Type];
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Unit)),
            node(2, TypeShape::Callable(callable())),
            node(
                3,
                TypeShape::Enum {
                    identity: id,
                    cases: vec![EnumCase {
                        name: "only".into(),
                        wire_name: "only".into(),
                        constructor_visibility: Visibility::Public,
                    }],
                },
            ),
        ],
        3,
    );
    r.graph.nodes[2].derives.push(Derive {
        protocol: "Eq".into(),
        codec_profile: None,
    });
    validate_request(&r).unwrap();
}
