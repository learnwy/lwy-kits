#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::codec_plan::{FieldPresence, SchemaId, SchemaNode};
use lwy_codegen::semantic::{graph::*, range_protocol::*, target_resource::*, validate::*};
use support::*;
#[test]
fn range_companion_and_opaque_validator_retain_the_original_request_map() {
    let (request, types, projection, range, integers) = range_fixture();
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    {
        let context = RangeValidationContextV1 {
            validation: &validation,
            range_declaration: &range,
            integer_declarations: &integers,
            approved_bindings: &projection.range_bindings,
        };
        let validated = validate_range_request_v1(&request, &context).unwrap();
        assert_eq!(
            validated.request().graph.nodes.last().unwrap().shape,
            TypeShape::Range(TypeId(2))
        );
    }
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(
        &resource,
        projection.binding.clone(),
        request.limits.clone(),
    );
    let bundle = Bundle(types.rendered.files);
    drop(request);
    drop(projection);
    let reader = read_target_type_resource_v1(&resource.bytes, &admission, &bundle).unwrap();
    let range = &reader.range_api().unwrap().ranges[0];
    assert_eq!(range.range, TypeId(17));
    for operation in &range.operations {
        assert_eq!(
            reader.symbol(&operation.target).unwrap().target,
            operation.target
        );
    }
}
#[test]
fn wrong_range_owner_wire_kind_factory_and_companion_associations_reject() {
    for case in 0..4 {
        let (mut request, types, mut projection, _, _) = range_fixture();
        match case {
            0 => projection.range_bindings[0].factory_revision = 0,
            1 => projection.range_bindings[0].integer = TypeId(3),
            2 => {
                request.graph.nodes[3].shape = TypeShape::Newtype {
                    identity: ConcreteTypeIdentity {
                        declaration: symbol("Fake", DeclarationKind::Newtype),
                        type_arguments: vec![],
                        const_arguments: vec![],
                        argument_order: vec![],
                    },
                    underlying: TypeId(2),
                }
            }
            _ => projection.range_companion = None,
        };
        assert!(target_type_resource_v1(&request, &types, &projection).is_err());
    }
}
#[test]
fn range_ord_rejects_transitively_through_the_frozen_structural_api() {
    let (mut request, _, _, _, _) = range_fixture();
    request.helper_contracts.clear();
    request.graph.nodes.last_mut().unwrap().derives = vec![];
    request.graph.nodes.push(TypeNode {
        id: TypeId(30),
        origin: OriginId(1),
        shape: TypeShape::List(TypeId(17)),
        derives: vec![Derive {
            protocol: "Ord".into(),
            codec_profile: None,
        }],
    });
    let error = validate_request(&request).unwrap_err();
    assert_eq!(error.code, RenderRejectCode::GraphInvalid);
    assert_eq!(error.issue, ValidationIssue::Kind);
}

#[test]
fn portable_range_retains_the_integer_child_and_appends_wire_bool_u64_in_order() {
    let (request, types, projection) = portable_range_fixture();
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(&resource, projection.binding, request.limits);
    let reader =
        read_target_type_resource_v1(&resource.bytes, &admission, &Bundle(types.rendered.files))
            .unwrap();
    let codec = reader.codec(0).unwrap();
    let support = &codec.range_support[0];
    assert_eq!(support.wire, SchemaId(2));
    assert_eq!(support.r#bool, SchemaId(3));
    assert_eq!(support.u64, SchemaId(4));
    assert!(matches!(
        codec.descriptor.definitions[&SchemaId(0)],
        SchemaNode::Scalar(ScalarKind::UInt8)
    ));
    let SchemaNode::Record { fields, .. } = &codec.descriptor.definitions[&support.wire] else {
        panic!("private Range wire record required");
    };
    assert_eq!(fields[0].child, SchemaId(0));
    assert_eq!(fields[1].child, support.u64);
    assert_eq!(fields[2].child, support.r#bool);
    assert_eq!(fields[3].child, support.u64);
    assert!(
        fields
            .iter()
            .all(|field| field.presence == FieldPresence::Required)
    );
}

#[test]
fn wrong_codec_map_and_wrong_range_append_map_have_distinct_errors() {
    let (request, types, mut projection) = portable_range_fixture();
    projection.codec_projections[0].source_nodes[0].schema_id = SchemaId(1);
    assert!(matches!(
        target_type_resource_v1(&request, &types, &projection),
        Err(TargetResourceReadErrorV1::ProjectionMismatch)
    ));
    let (request, types, mut projection) = portable_range_fixture();
    projection.codec_projections[0].range_support[0].r#bool = SchemaId(4);
    assert!(matches!(
        target_type_resource_v1(&request, &types, &projection),
        Err(TargetResourceReadErrorV1::RangeMismatch)
    ));
}

#[test]
fn all_eight_integer_bindings_keep_their_exact_concrete_argument() {
    for kind in [
        ScalarKind::Int8,
        ScalarKind::Int16,
        ScalarKind::Int32,
        ScalarKind::Int64,
        ScalarKind::UInt8,
        ScalarKind::UInt16,
        ScalarKind::UInt32,
        ScalarKind::UInt64,
    ] {
        let (request, _, projection, range, integers) = range_fixture_for(kind);
        let validation = RenderValidationContext {
            semantics: request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        let context = RangeValidationContextV1 {
            validation: &validation,
            range_declaration: &range,
            integer_declarations: &integers,
            approved_bindings: &projection.range_bindings,
        };
        let validated = validate_range_request_v1(&request, &context).unwrap();
        assert_eq!(
            validated.request().graph.nodes[0].shape,
            TypeShape::Scalar(kind)
        );
        assert_eq!(validated.bindings()[0].identity.type_arguments, [TypeId(2)]);
    }
}
