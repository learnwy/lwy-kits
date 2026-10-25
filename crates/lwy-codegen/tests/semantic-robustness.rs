mod support;
use lwy_codegen::semantic::{codec_plan::*, graph::*, validate::*};
use support::*;

#[test]
fn reordered_graph_definitions_preserve_descriptor_identity_and_recursive_edges() {
    let r = tree();
    let baseline = validate_request(&r).unwrap().codec_plans().to_vec();
    let mut reordered = r.clone();
    reordered.graph.nodes.reverse();
    assert_eq!(
        validate_request(&reordered).unwrap().codec_plans(),
        baseline
    );
}

#[test]
fn deeply_nested_finite_schema_is_planned_without_recursive_stack_traversal() {
    let mut r = request(vec![node(0, TypeShape::Scalar(ScalarKind::Decimal))], 0);
    for id in 1..4096 {
        r.graph
            .nodes
            .push(node(id, TypeShape::List(TypeId(id - 1))));
    }
    let root = r.graph.nodes.last().unwrap().id;
    r.graph.roots = vec![root];
    r.codecs.push(codec(root.0));
    let v = validate_request(&r).unwrap();
    let schema = &v.codec_plans()[0].schema;
    let mut current = schema.root;
    let mut visited = std::collections::BTreeSet::new();
    loop {
        assert!(
            visited.insert(current),
            "acyclic list chain acquired a cycle"
        );
        match &schema.definitions[&current] {
            SchemaNode::Array {
                element,
                length: None,
            } => current = *element,
            leaf => {
                assert_eq!(*leaf, SchemaNode::Scalar(ScalarKind::Decimal));
                break;
            }
        }
    }
}

#[test]
fn serializable_derivation_checks_shape_without_inventing_a_named_codec() {
    let mut r = request(vec![node(1, TypeShape::Scalar(ScalarKind::Decimal))], 1);
    r.graph.nodes[0].derives.push(Derive {
        protocol: "Serializable".into(),
        codec_profile: Some(CodecProfile::PortableJsonV1),
    });
    validate_request(&r).unwrap();
    r.graph.nodes[0].shape = TypeShape::Scalar(ScalarKind::Regex);
    assert_eq!(
        validate_request(&r).unwrap_err().code,
        RenderRejectCode::UnsupportedCodec
    );
}

#[test]
fn never_cannot_be_a_codec_root_but_remains_an_unreachable_sum_payload() {
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Never)),
            node(2, TypeShape::Option(TypeId(1))),
        ],
        1,
    );
    r.codecs.push(codec(1));
    assert_eq!(
        validate_request(&r).unwrap_err().code,
        RenderRejectCode::UnsupportedCodec
    );
    r.codecs[0] = codec(2);
    let v = validate_request(&r).unwrap();
    let schema = &v.codec_plans()[0].schema;
    let SchemaNode::Option(child) = schema.definitions[&schema.root] else {
        panic!("option");
    };
    assert_eq!(schema.definitions[&child], SchemaNode::Never);
}

#[test]
fn nullable_newtype_cannot_hide_a_null_producing_underlying_schema() {
    let r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Json)),
            node(
                2,
                TypeShape::Newtype {
                    identity: identity("Payload", DeclarationKind::Newtype),
                    underlying: TypeId(1),
                },
            ),
            node(3, TypeShape::Nullable(TypeId(2))),
        ],
        3,
    );
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Presence
    );
}

#[test]
fn every_selected_wire_scalar_retains_its_exact_kind() {
    let kinds = [
        ScalarKind::Bool,
        ScalarKind::Unit,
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
        ScalarKind::Duration,
        ScalarKind::Json,
    ];
    for kind in kinds {
        let mut r = request(vec![node(1, TypeShape::Scalar(kind))], 1);
        r.codecs.push(codec(1));
        let v = validate_request(&r).unwrap();
        let schema = &v.codec_plans()[0].schema;
        assert_eq!(schema.definitions[&schema.root], SchemaNode::Scalar(kind));
    }
}
