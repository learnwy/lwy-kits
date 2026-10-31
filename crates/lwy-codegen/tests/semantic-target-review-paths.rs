#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{render_control::*, symbol::*, target_resource::*, validate::*};
use support::*;
fn rename(
    types: &mut lwy_codegen::semantic::target_types::TargetTypesV1,
    projection: &mut TargetResourceProjectionV1,
    path: &str,
) {
    types.rendered.files[0].path = path.into();
    for symbol in &mut types.rendered.symbols {
        symbol.target.artifact = path.into();
    }
    for operation in &mut types.api.operations {
        operation.target.artifact = path.into();
    }
    for binding in &mut projection.symbol_bindings {
        binding.target.artifact = path.into();
    }
}
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
#[test]
fn del_and_c1_controls_reject_for_artifacts_and_logical_source_paths() {
    for path in ["x\u{7f}.ts", "x\u{85}.ts"] {
        let (request, mut types, mut projection) = fixture(None);
        let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let mut artifact_admission = admission(
            &resource,
            projection.binding.clone(),
            request.limits.clone(),
        );
        let text = String::from_utf8(resource.bytes.clone()).unwrap();
        resource.bytes = text.replace("fixture.ts", path).into_bytes();
        retag(&mut resource, &mut artifact_admission);
        rename(&mut types, &mut projection, path);
        assert!(matches!(
            read_target_type_resource_v1(
                &resource.bytes,
                &artifact_admission,
                &Bundle(types.rendered.files.clone())
            ),
            Err(TargetResourceReadErrorV1::Integrity)
        ));
        assert!(matches!(
            target_type_resource_v1(&request, &types, &projection),
            Err(TargetResourceReadErrorV1::Integrity)
        ));
        let (mut request, mut types, projection) = fixture(None);
        let mut source_resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let mut source_admission = admission(
            &source_resource,
            projection.binding.clone(),
            request.limits.clone(),
        );
        source_resource.bytes = String::from_utf8(source_resource.bytes.clone())
            .unwrap()
            .replace("fixture.lwy", path)
            .into_bytes();
        retag(&mut source_resource, &mut source_admission);
        assert!(matches!(
            read_target_type_resource_v1(
                &source_resource.bytes,
                &source_admission,
                &Bundle(types.rendered.files.clone())
            ),
            Err(TargetResourceReadErrorV1::GraphInvalid)
        ));
        request.origins.entries[0]
            .source
            .as_mut()
            .unwrap()
            .file
            .path = path.into();
        types.rendered.origins = request.origins.clone();
        assert!(matches!(
            target_type_resource_v1(&request, &types, &projection),
            Err(TargetResourceReadErrorV1::GraphInvalid)
        ));
        let probe = Continue;
        assert!(
            matches!(assemble_fixture(&request,&types,&projection,SourceRenderControlV1{probe:&probe,max_work_between_polls:1}),Err(SourceTypeRenderErrorV1::Rejected(error))if error.code==RenderRejectCode::GraphInvalid)
        );
    }
    let (request, mut types, mut projection) = fixture(None);
    rename(&mut types, &mut projection, "雪/Å.ts");
    assert!(target_type_resource_v1(&request, &types, &projection).is_ok());
}
fn extra(path: &str) -> ArtifactFile {
    let bytes = b"// structural fixture\n".to_vec();
    ArtifactFile {
        path: path.into(),
        kind: ArtifactKind::TargetSource,
        content: digest(&bytes),
        bytes,
        media_type: "text/typescript".into(),
        origin_ids: vec![lwy_codegen::semantic::graph::OriginId(1)],
    }
}
#[test]
fn unicode_case_collisions_and_lowercase_expansion_reject_without_narrowing_paths() {
    for (first, second) in [("Å.ts", "å.ts"), ("İ.ts", "i\u{307}.ts")] {
        let (request, mut types, projection) = fixture(None);
        types.rendered.files.extend([extra(first), extra(second)]);
        assert!(matches!(
            target_type_resource_v1(&request, &types, &projection),
            Err(TargetResourceReadErrorV1::Integrity)
        ));
    }
    let (request, mut types, projection) = fixture(None);
    types.rendered.files.extend([extra("Å.ts"), extra("Ø.ts")]);
    let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let mut admission = admission(&resource, projection.binding, request.limits);
    assert!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        )
        .is_ok()
    );
    let text = String::from_utf8(resource.bytes.clone()).unwrap();
    assert!(text.contains("Ø.ts"));
    resource.bytes = text.replace("Ø.ts", "å.ts").into_bytes();
    retag(&mut resource, &mut admission);
    types
        .rendered
        .files
        .iter_mut()
        .find(|file| file.path == "Ø.ts")
        .unwrap()
        .path = "å.ts".into();
    assert!(matches!(
        read_target_type_resource_v1(&resource.bytes, &admission, &Bundle(types.rendered.files)),
        Err(TargetResourceReadErrorV1::Integrity)
    ));
}
