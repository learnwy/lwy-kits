#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::target_resource::*;
use support::*;

#[test]
fn signed_editor_revision_preserves_the_full_owner_decided_domain() {
    for value in [None, Some(i32::MIN), Some(-1), Some(0), Some(i32::MAX)] {
        let (request, types, projection) = fixture(value);
        let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let expected = match value {
            None => "null".into(),
            Some(value) => format!("\"{value}\""),
        };
        assert!(
            String::from_utf8(resource.bytes.clone())
                .unwrap()
                .contains(&format!("\"editor_version\":{expected}"))
        );
        let admission = admission(&resource, projection.binding, request.limits);
        assert!(
            read_target_type_resource_v1(
                &resource.bytes,
                &admission,
                &Bundle(types.rendered.files)
            )
            .is_ok()
        );
    }
}
#[test]
fn noncanonical_signed_spelling_is_encoding_under_matching_synthetic_admission() {
    for replacement in [
        "-1",
        "true",
        "\"-0\"",
        "\"+1\"",
        "\"01\"",
        "\"-01\"",
        "\" 1\"",
        "\"1.0\"",
        "\"1e0\"",
        "\"١\"",
        "\"2147483648\"",
        "\"-2147483649\"",
    ] {
        let (request, types, projection) = fixture(Some(-1));
        let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let mut admission = admission(&resource, projection.binding, request.limits);
        replace(
            &mut resource,
            &mut admission,
            "\"editor_version\":\"-1\"",
            &format!("\"editor_version\":{replacement}"),
        );
        assert!(
            matches!(
                read_target_type_resource_v1(
                    &resource.bytes,
                    &admission,
                    &Bundle(types.rendered.files)
                ),
                Err(TargetResourceReadErrorV1::Encoding)
            ),
            "{replacement}"
        );
    }
}
#[test]
fn closed_wire_rejects_unknown_duplicate_missing_fields_versions_and_noncanonical_bytes() {
    for (old, new) in [
        ("\"major\":\"1\"", "\"major\":\"2\""),
        ("\"minor\":\"0\"", "\"minor\":\"00\""),
        ("\"schema\":", "\"unknown\":null,\"schema\":"),
        ("\"major\":\"1\",", "\"major\":\"1\",\"major\":\"1\","),
        ("\"minor\":\"0\",", ""),
        ("{\"schema\":", "{ \"schema\":"),
    ] {
        let (request, types, projection) = fixture(None);
        let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let mut admission = admission(&resource, projection.binding, request.limits);
        replace(&mut resource, &mut admission, old, new);
        assert!(matches!(
            read_target_type_resource_v1(
                &resource.bytes,
                &admission,
                &Bundle(types.rendered.files)
            ),
            Err(TargetResourceReadErrorV1::Encoding)
        ));
    }
}
#[test]
fn unchanged_trusted_digest_takes_precedence_over_wire_validation() {
    let (request, types, projection) = fixture(None);
    let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(&resource, projection.binding, request.limits);
    resource.bytes[0] = b'[';
    assert!(matches!(
        read_target_type_resource_v1(&resource.bytes, &admission, &Bundle(types.rendered.files)),
        Err(TargetResourceReadErrorV1::Integrity)
    ));
}
