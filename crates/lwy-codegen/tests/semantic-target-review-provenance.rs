#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, validate::*,
};
use support::*;
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn rewrite_all(
    resource: &mut lwy_codegen::semantic::symbol::ArtifactFile,
    admission: &mut TargetResourceAdmissionV1,
    old: &str,
    new: &str,
) {
    let text = String::from_utf8(resource.bytes.clone()).unwrap();
    assert!(text.contains(old));
    resource.bytes = text.replace(old, new).into_bytes();
    retag(resource, admission);
}
#[test]
fn required_origin_payloads_and_unique_direct_parents_reject_before_any_owner() {
    for case in 0..3 {
        let (mut request, mut types, projection) = fixture(None);
        request.origins.entries[0].transform = OriginTransform::Synthetic;
        request.origins.entries[0].source = None;
        if case == 2 {
            request.origins.entries.push(OriginEntry {
                id: OriginId(2),
                source: None,
                parents: vec![OriginId(1)],
                transform: OriginTransform::Synthetic,
                symbol: None,
                instance: None,
                helper: None,
            });
        }
        types.rendered.origins = request.origins.clone();
        let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let mut admission = admission(
            &resource,
            projection.binding.clone(),
            request.limits.clone(),
        );
        assert!(
            read_target_type_resource_v1(
                &resource.bytes,
                &admission,
                &Bundle(types.rendered.files.clone())
            )
            .is_ok()
        );
        match case {
            0 => {
                rewrite_all(
                    &mut resource,
                    &mut admission,
                    "\"transform\":{\"tag\":\"Synthetic\",\"fields\":[]}",
                    "\"transform\":{\"tag\":\"Source\",\"fields\":[]}",
                );
                request.origins.entries[0].transform = OriginTransform::Source;
            }
            1 => {
                rewrite_all(
                    &mut resource,
                    &mut admission,
                    "\"transform\":{\"tag\":\"Synthetic\",\"fields\":[]}",
                    "\"transform\":{\"tag\":\"Helper\",\"fields\":[]}",
                );
                request.origins.entries[0].transform = OriginTransform::Helper;
            }
            _ => {
                rewrite_all(
                    &mut resource,
                    &mut admission,
                    "\"parents\":[\"1\"]",
                    "\"parents\":[\"1\",\"1\"]",
                );
                request.origins.entries[1].parents.push(OriginId(1));
            }
        }
        assert!(matches!(
            read_target_type_resource_v1(
                &resource.bytes,
                &admission,
                &Bundle(types.rendered.files.clone())
            ),
            Err(TargetResourceReadErrorV1::GraphInvalid)
        ));
        types.rendered.origins = request.origins.clone();
        let probe = Continue;
        assert!(
            matches!(assemble_fixture(&request,&types,&projection,SourceRenderControlV1{probe:&probe,max_work_between_polls:1}),Err(SourceTypeRenderErrorV1::Rejected(error))if error.code==RenderRejectCode::GraphInvalid)
        );
    }
    let (mut request, mut types, projection) = fixture(None);
    request.origins.entries.push(OriginEntry {
        id: OriginId(2),
        source: None,
        parents: vec![OriginId(1)],
        transform: OriginTransform::Helper,
        symbol: None,
        instance: None,
        helper: Some(revision("helper-origin")),
    });
    types.rendered.origins = request.origins.clone();
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(
        &resource,
        projection.binding.clone(),
        request.limits.clone(),
    );
    assert!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        )
        .is_ok()
    );
    let probe = Continue;
    assert!(
        assemble_fixture(
            &request,
            &types,
            &projection,
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1
            }
        )
        .is_ok()
    );
}

#[test]
fn fresh_reader_requires_module_identity_order_while_encoder_accepts_unordered_input() {
    let (mut request, types, projection) = fixture(None);
    let mut first = symbol("First", DeclarationKind::Record).module;
    first.path = vec!["alpha".into()];
    let mut second = first.clone();
    second.path = vec!["beta".into()];
    request.module_names = vec![
        ModuleName {
            module: second,
            target: vec!["second".into()],
        },
        ModuleName {
            module: first,
            target: vec!["first".into()],
        },
    ];
    let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let mut admission = admission(
        &resource,
        projection.binding.clone(),
        request.limits.clone(),
    );
    assert!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        )
        .is_ok()
    );
    // Swapping both complete identities and target tokens reverses only the two
    // keyed entries, retaining their association and all other canonical bytes.
    let text = String::from_utf8(resource.bytes.clone()).unwrap();
    assert!(text.contains("\"path\":[\"alpha\"]"));
    assert!(text.contains("\"path\":[\"beta\"]"));
    resource.bytes = text
        .replace("\"path\":[\"alpha\"]", "\"path\":[\"TEMP\"]")
        .replace("\"path\":[\"beta\"]", "\"path\":[\"alpha\"]")
        .replace("\"path\":[\"TEMP\"]", "\"path\":[\"beta\"]")
        .replace("\"target\":[\"first\"]", "\"target\":[\"TEMP\"]")
        .replace("\"target\":[\"second\"]", "\"target\":[\"first\"]")
        .replace("\"target\":[\"TEMP\"]", "\"target\":[\"second\"]")
        .into_bytes();
    retag(&mut resource, &mut admission);
    assert!(matches!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        ),
        Err(TargetResourceReadErrorV1::Encoding)
    ));
    request.module_names[0].target = request.module_names[1].target.clone();
    assert!(matches!(
        target_type_resource_v1(&request, &types, &projection),
        Err(TargetResourceReadErrorV1::DuplicateKey)
    ));
}

#[test]
fn original_mapping_laws_hold_in_resource_encoding_without_equating_output_maps() {
    let (mut request, types, projection) = fixture(None);
    request.origins.mappings.push(original_mapping());
    assert!(types.rendered.origins.mappings.is_empty());
    assert!(target_type_resource_v1(&request, &types, &projection).is_ok());
    let mut failures = Vec::new();
    for case in ORIGINAL_MAPPING_CASES {
        let mut request = request.clone();
        corrupt_original_mapping(&mut request.origins.mappings[0], case);
        let expected = original_mapping_error(case);
        let actual = target_type_resource_v1(&request, &types, &projection).err();
        if actual != Some(expected) {
            failures.push((case, expected, actual));
        }
    }
    assert!(
        failures.is_empty(),
        "original request mapping encoding: {failures:?}"
    );
}
#[test]
fn original_mapping_laws_hold_in_fresh_admission_with_matching_synthetic_integrity() {
    let (mut request, types, projection) = fixture(None);
    let valid = original_mapping();
    request.origins.mappings.push(valid.clone());
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let trusted = admission(&resource, projection.binding, request.limits);
    let bundle = Bundle(types.rendered.files);
    assert!(read_target_type_resource_v1(&resource.bytes, &trusted, &bundle).is_ok());
    let mut failures = Vec::new();
    for case in ORIGINAL_MAPPING_CASES {
        let mut invalid = valid.clone();
        corrupt_original_mapping(&mut invalid, case);
        let mut resource = resource.clone();
        let mut trusted = trusted.clone();
        replace(
            &mut resource,
            &mut trusted,
            &mapping_wire(&valid),
            &mapping_wire(&invalid),
        );
        let expected = original_mapping_error(case);
        let actual = read_target_type_resource_v1(&resource.bytes, &trusted, &bundle).err();
        if actual != Some(expected) {
            failures.push((case, expected, actual));
        }
    }
    assert!(
        failures.is_empty(),
        "original request mapping fresh admission: {failures:?}"
    );
}
#[test]
fn original_mapping_laws_hold_in_controlled_assembly_before_publishing_an_owner() {
    let (mut request, types, projection) = fixture(None);
    request.origins.mappings.push(original_mapping());
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    assert!(assemble_fixture(&request, &types, &projection, control).is_ok());
    let mut failures = Vec::new();
    for case in ORIGINAL_MAPPING_CASES {
        let mut request = request.clone();
        corrupt_original_mapping(&mut request.origins.mappings[0], case);
        let expected = if matches!(case, OriginalMappingCase::Digest) {
            RenderRejectCode::ContractMismatch
        } else {
            RenderRejectCode::GraphInvalid
        };
        let actual = assemble_fixture(&request, &types, &projection, control)
            .err()
            .map(|error| match error {
                SourceTypeRenderErrorV1::Rejected(error) => error.code,
                other => panic!("unexpected terminal control: {other:?}"),
            });
        if actual != Some(expected) {
            failures.push((case, expected, actual));
        }
    }
    assert!(
        failures.is_empty(),
        "original request mapping controlled assembly: {failures:?}"
    );
}

#[test]
fn distinct_valid_original_map_keeps_generated_output_artifact_and_span_joins() {
    let (mut request, mut types, projection) = fixture(None);
    request.origins.mappings.push(original_mapping());
    let artifact = &types.rendered.files[0];
    let output = GeneratedMapping {
        artifact: artifact.path.clone(),
        artifact_content: digest(&artifact.bytes),
        generated: ByteRange {
            start: 0,
            end: artifact.bytes.len() as u64,
        },
        origins: vec![OriginId(1)],
        role: MappingRole::GeneratedGlue,
    };
    types.rendered.origins.mappings.push(output);
    assert_ne!(request.origins.mappings, types.rendered.origins.mappings);
    assert!(target_type_resource_v1(&request, &types, &projection).is_ok());
    for case in 0..3 {
        let mut types = types.clone();
        let mapping = &mut types.rendered.origins.mappings[0];
        match case {
            0 => mapping.artifact = "missing-output.ts".into(),
            1 => mapping.artifact_content = digest(b"different artifact"),
            _ => mapping.generated.end += 1,
        }
        assert_eq!(
            target_type_resource_v1(&request, &types, &projection).err(),
            Some(TargetResourceReadErrorV1::SymbolMismatch)
        );
    }
}
