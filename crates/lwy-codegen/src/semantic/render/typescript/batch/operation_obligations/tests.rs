//! Independent request checks, without any actual-output table to copy.
use super::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::render_control::*;

fn request_with_field(visibility: Visibility) -> TypeEmissionRequest {
    let mut request = super::super::super::text::tests::request();
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(1),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![],
        },
        TypeNode {
            id: TypeId(2),
            origin: OriginId(2),
            shape: TypeShape::Record {
                identity: ConcreteTypeIdentity {
                    declaration: frame(),
                    type_arguments: vec![],
                    const_arguments: vec![],
                    argument_order: vec![],
                },
                fields: vec![RenderedField {
                    name: "flag".into(),
                    wire_name: "flag".into(),
                    ty: TypeId(1),
                    optional: false,
                    visibility,
                    origin: OriginId(3),
                }],
            },
            derives: vec![],
        },
    ];
    request.graph.roots = vec![TypeId(2)];
    request
}

#[test]
fn omitting_a_public_field_from_both_tables_is_rejected_from_the_graph() {
    let request = request_with_field(Visibility::Public);
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let error = check(&request, &[], &mut owner).unwrap_err();
    let SourceTypeRenderErrorV1::Rejected(error) = error else {
        panic!("missing operation");
    };
    assert_eq!(error.code, RenderRejectCode::GraphInvalid);
    assert_eq!(error.diagnostics[0].origin, Some(OriginId(3)));
}

#[test]
fn private_fields_keep_lifetime_obligations_without_a_public_field_obligation() {
    let request = request_with_field(Visibility::Private);
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let error = check(&request, &[], &mut owner).unwrap_err();
    let SourceTypeRenderErrorV1::Rejected(error) = error else {
        panic!("missing lifetime entry");
    };
    // The required lifetime belongs to the record, not its inaccessible field.
    assert_eq!(error.diagnostics[0].origin, Some(OriginId(2)));
}

#[test]
fn a_requested_protocol_cannot_be_omitted_with_its_output() {
    let mut request = request_with_field(Visibility::Private);
    request.graph.nodes[0].derives.push(Derive {
        protocol: "Eq".into(),
        codec_profile: None,
    });
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let error = check(&request, &[], &mut owner).unwrap_err();
    let SourceTypeRenderErrorV1::Rejected(error) = error else {
        panic!("missing protocol operation");
    };
    assert_eq!(error.code, RenderRejectCode::GraphInvalid);
    assert_eq!(error.diagnostics[0].origin, Some(OriginId(1)));
}

#[test]
fn a_named_codec_cannot_disappear_from_both_operation_tables() {
    let mut request = request_with_field(Visibility::Private);
    request.graph.nodes.truncate(1);
    request.graph.roots = vec![TypeId(1)];
    request
        .codecs
        .push(crate::semantic::codec_plan::CodecRequest {
            root: TypeId(1),
            identity: crate::semantic::codec_plan::CodecIdentity {
                edition: "test".into(),
                package: "synthetic".into(),
                module: "fixture".into(),
                root_type: "Flag".into(),
                profile: CodecProfile::PortableJsonV1,
                schema_version: 1,
            },
            newtype_conversions: vec![],
        });
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 16,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let error = check(&request, &[], &mut owner).unwrap_err();
    let SourceTypeRenderErrorV1::Rejected(error) = error else {
        panic!("missing selected codec");
    };
    assert_eq!(error.code, RenderRejectCode::GraphInvalid);
    assert_eq!(error.diagnostics[0].origin, Some(OriginId(1)));
}
