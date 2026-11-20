//! Ordinary API omission cannot erase the independent request's required operation.
use crate::semantic::render::typescript::support::test_support::Continue;
use super::*;
use crate::semantic::render_control::*;

#[test]
fn an_ordinary_requested_operation_cannot_disappear_with_its_symbol_binding() {
    let mut request = super::super::super::text::tests::request();
    request.graph.nodes.push(TypeNode {
        id: TypeId(17),
        origin: OriginId(1),
        derives: vec![Derive {
            protocol: "Eq".into(),
            codec_profile: None,
        }],
        shape: TypeShape::Scalar(ScalarKind::Bool),
    });
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let api = TargetTypeApiV1 {
        schema: "lwy.target-type-api".into(),
        major: 1,
        minor: 0,
        dialect: request.dialect.clone(),
        operations: vec![],
        frames: vec![],
        requirements: vec![],
    };
    let error = check_api(&request, &api, &[], &mut owner).unwrap_err();
    assert!(
        matches!(error, SourceTypeRenderErrorV1::Rejected(error) if error.code == RenderRejectCode::GraphInvalid && error.diagnostics[0].origin == Some(OriginId(1)))
    );
}
