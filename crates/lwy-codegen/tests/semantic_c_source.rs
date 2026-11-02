#![cfg(feature = "semantic-c-source")]
mod support;
mod native_declarations;
use lwy_codegen::semantic::{
    native_declarations::*, render::c::source::*, render_control::*, target_resource::*,
};
use native_declarations::*;
use sha2::{Digest as _, Sha256};

#[test]
fn actual_app_prototypes_reach_source_frame_schema_files_and_strict_readback() {
    let f = Fixture::new();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
    let mut expected = f.expected();
    expected.requirements.key_inventory =
        c_source_key_inventory(&f.declarations, &mut work).unwrap();
    let requirements = expected.requirements.clone();
    let native = read_c_native_declarations_v1(
        f.candidate(&expected.original),
        &expected,
        &requirements,
        &mut work,
    )
    .unwrap();
    let selected = native.select(&requirements, &expected, &mut work).unwrap();
    let options = f.options(&selected, &requirements);
    let rendered = render_c_source_types(
        &f.request,
        &f.declarations,
        &options,
        &f.validation(),
        &mut work,
    )
    .unwrap();
    let api = c_source_module_api(&rendered, &options, &mut work).unwrap();
    let files = rendered.files(&options, &mut work).unwrap();
    let header = files.iter().find(|file| file.path == api.header).unwrap();
    let text = std::str::from_utf8(&header.bytes).unwrap();
    let values = api
        .native
        .iter()
        .find(|p| p.native_id == "lwy_call_values")
        .unwrap();
    let native_values = selected
        .function(FunctionId::lwy_call_values, &requirements, &mut work)
        .unwrap();
    assert_eq!(native_values.prototype.parameters[1].pointers.len(), 2);
    assert!(text.contains(&values.target.name));
    assert!(text.contains("lwy_call_pending f_2[1]"));
    assert!(api.types.iter().all(|t| files.iter().any(|file| {
        file.path == api.source
            && std::str::from_utf8(&file.bytes)
                .unwrap()
                .contains(&t.schema.name)
    })));
    // Optional host-selected artifact export for the separately allocated public C consumer.
    // This does not execute a compiler, discover a package or issue Source authority.
    if let Some(directory) = std::env::var_os("LWY_C_SOURCE_OUTPUT_DIR") {
        let directory = std::path::PathBuf::from(directory);
        assert!(directory.is_dir());
        for file in files {
            assert!(!file.path.contains('/'));
            std::fs::write(directory.join(&file.path), &file.bytes).unwrap();
        }
        let bool_schema = &api
            .types
            .iter()
            .find(|t| t.ty == lwy_codegen::semantic::graph::TypeId(1))
            .unwrap()
            .schema
            .name;
        let linked_schema = &api
            .types
            .iter()
            .find(|t| t.ty == lwy_codegen::semantic::graph::TypeId(4))
            .unwrap()
            .schema
            .name;
        let frame = &api
            .symbols
            .iter()
            .find(|s| s.key.category == CSourceKeyCategoryV1::FrameLayout)
            .unwrap()
            .target
            .name;
        let c = format!(
            "#include \"{}\"\n#include <assert.h>\nint main(void) {{\n    {} p = lwy_call_values;\n    assert(p != NULL);\n    lwy_value_work_schema_v1 b = {}();\n    assert(b.schema.kind == LWY_VALUE_BOOL && b.schema.type.id == 101u);\n    lwy_value_link_schema f = {}();\n    assert(f.type.id == 104u && f.contract.id != 0u);\n    assert(sizeof({}) >= sizeof(lwy_call_pending));\n    return 0;\n}}\n",
            api.header, values.target.name, bool_schema, linked_schema, frame
        );
        std::fs::write(directory.join("public-consumer.c"), c).unwrap();
    }
    // Path-only mutations retain every original byte/hash, so they isolate file binding.
    for (destination, error) in [
        (
            "renamed-manifest.json",
            CNativeDeclarationErrorV1::SourceAssociationMismatch,
        ),
        (api.header.as_str(), CNativeDeclarationErrorV1::Duplicate),
        (api.source.as_str(), CNativeDeclarationErrorV1::Duplicate),
    ] {
        let mut changed = files.to_vec();
        changed
            .iter_mut()
            .find(|f| f.kind == lwy_codegen::semantic::symbol::ArtifactKind::Manifest)
            .unwrap()
            .path = destination.into();
        assert_eq!(
            read_c_source_module_candidate(&rendered, &changed, &options, &mut work).map(|_| ()),
            Err(error)
        );
    }
    assert_eq!(
        c_source_module_api(&rendered, &options, &mut work).unwrap(),
        api
    );
    // A self-rehashed changed companion cannot replace the private emitted witness.
    let mut changed = files.to_vec();
    let file = changed.iter_mut().find(|f| f.path == api.header).unwrap();
    file.bytes.extend_from_slice(b"/* drift */");
    file.content.0 = format!("{:x}", Sha256::digest(&file.bytes));
    assert!(read_c_source_module_candidate(&rendered, &changed, &options, &mut work).is_err());
    let mut another = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
    assert!(matches!(
        selected.check(&requirements, &mut another),
        Err(CNativeDeclarationErrorV1::SourceAssociationMismatch)
    ));
}
#[test]
fn independent_catalogue_rejects_pointer_context_and_result_mutations_after_byte_lock_is_updated() {
    let f = Fixture::new();
    for (from, to) in [
        (
            "\"base\":\"lwy_value_context\",\"base_const\":false,\"pointers\":[\"mutable\",\"mutable\"]",
            "\"base\":\"lwy_value_context\",\"base_const\":false,\"pointers\":[\"mutable\"]",
        ),
        (
            "\"base\":\"lwy_call_context\"",
            "\"base\":\"lwy_runtime_id\"",
        ),
        ("\"base\":\"lwy_call_status\"", "\"base\":\"uint32_t\""),
        (
            "\"base\":\"lwy_value\",\"base_const\":true",
            "\"base\":\"lwy_value\",\"base_const\":false",
        ),
    ] {
        let bytes = std::str::from_utf8(RESOURCE)
            .unwrap()
            .replacen(from, to, 1)
            .into_bytes();
        assert_ne!(bytes, RESOURCE);
        let probe = Continue;
        let c = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut w = SourceTargetWorkV1::new(&f.request, &c, None).unwrap();
        let mut e = f.expected();
        e.original.artifacts[0].content.0 = format!("{:x}", Sha256::digest(&bytes));
        e.original.artifacts[0].bytes = bytes.len() as u64;
        let candidate = CNativeCandidateV1 {
            resource_bytes: &bytes,
            headers: HEADERS,
            actual: &e.original,
        };
        assert!(matches!(
            read_c_native_declarations_v1(candidate, &e, &e.requirements, &mut w),
            Err(CNativeDeclarationErrorV1::NativePrototypeMismatch)
        ));
    }
}
#[test]
fn original_package_requirements_and_native_wire_are_independent_rejections() {
    let f = Fixture::new();
    for mutation in [0, 1, 2, 3, 4, 5] {
        let probe = Continue;
        let c = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut w = SourceTargetWorkV1::new(&f.request, &c, None).unwrap();
        let e = f.expected();
        let mut actual = e.original.clone();
        let mut req = e.requirements.clone();
        let mut bytes = RESOURCE.to_vec();
        match mutation {
            0 => actual.build.profile = support::digest('e'),
            1 => actual.artifacts[1].content = support::digest('e'),
            2 => req.input_identity = support::digest('e'),
            3 => {
                bytes.insert(0, b' ');
            }
            4 => {
                bytes = std::str::from_utf8(RESOURCE)
                    .unwrap()
                    .replace("\"catalogue_revision\":1", "\"catalogue_revision\":2")
                    .into_bytes();
            }
            _ => {
                req.uses.pop();
            }
        }
        assert!(
            read_c_native_declarations_v1(
                CNativeCandidateV1 {
                    resource_bytes: &bytes,
                    headers: HEADERS,
                    actual: &actual
                },
                &e,
                &req,
                &mut w
            )
            .is_err()
        );
    }
}
#[test]
fn same_original_work_retains_first_terminal_without_refill_or_partial_selection() {
    use std::cell::Cell;
    struct Stop(Cell<usize>);
    impl RenderControlProbeV1 for Stop {
        fn poll(&self) -> RenderControlStateV1 {
            let n = self.0.get();
            self.0.set(n + 1);
            if n > 4 {
                RenderControlStateV1::Cancelled
            } else {
                RenderControlStateV1::Continue
            }
        }
    }
    let f = Fixture::new();
    let probe = Stop(Cell::new(0));
    let c = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut w = SourceTargetWorkV1::new(&f.request, &c, None).unwrap();
    let e = f.expected();
    assert!(matches!(
        read_c_native_declarations_v1(f.candidate(&e.original), &e, &e.requirements, &mut w),
        Err(CNativeDeclarationErrorV1::Cancelled)
    ));
    let spent = w.performed();
    assert!(matches!(w.poll(), Err(SourceTypeRenderErrorV1::Cancelled)));
    assert_eq!(w.performed(), spent);
}
#[test]
fn malformed_canonical_sets_limits_and_semantic_signatures_fail_at_their_own_boundaries() {
    let f = Fixture::new();
    let original: serde_json::Value = serde_json::from_slice(RESOURCE).unwrap();
    for mutation in 0..7 {
        let mut resource = original.clone();
        match mutation {
            0 => {
                resource["functions"].as_array_mut().unwrap().remove(0);
            }
            1 => {
                let first = resource["functions"][0].clone();
                resource["functions"]
                    .as_array_mut()
                    .unwrap()
                    .insert(0, first);
            }
            2 => {
                resource["functions"].as_array_mut().unwrap().swap(0, 1);
            }
            3 => {
                resource["unknown"] = serde_json::json!(true);
            }
            4 => {
                resource["functions"][0]["prototype"]["parameters"] = serde_json::json!([]);
            }
            5 => {
                resource["abi"]["source_config"] = serde_json::json!(4);
            }
            _ => {
                resource["types"][0]["form"] = serde_json::json!("opaque");
            }
        }
        let mut bytes = serde_json::to_vec(&resource).unwrap();
        bytes.push(b'\n');
        let probe = Continue;
        let c = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut w = SourceTargetWorkV1::new(&f.request, &c, None).unwrap();
        let mut e = f.expected();
        e.original.artifacts[0].content.0 = format!("{:x}", Sha256::digest(&bytes));
        e.original.artifacts[0].bytes = bytes.len() as u64;
        assert!(
            read_c_native_declarations_v1(
                CNativeCandidateV1 {
                    resource_bytes: &bytes,
                    headers: HEADERS,
                    actual: &e.original
                },
                &e,
                &e.requirements,
                &mut w
            )
            .is_err()
        );
    }
    let probe = Continue;
    let c = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut small = f.request.clone();
    small.limits.steps = 100;
    let mut w = SourceTargetWorkV1::new(&small, &c, None).unwrap();
    let e = f.expected();
    assert!(matches!(
        read_c_native_declarations_v1(f.candidate(&e.original), &e, &e.requirements, &mut w),
        Err(CNativeDeclarationErrorV1::Limit)
    ));
    let mut w = SourceTargetWorkV1::new(&f.request, &c, None).unwrap();
    let mut req = e.requirements.clone();
    // Native prototypes stay byte-identical while the source-neutral helper selection changes.
    req.semantic_helpers
        .push(lwy_codegen::semantic::request::HelperContract {
            id: "synthetic.changed".into(),
            revision: support::revision(),
            public_entry: "synthetic".into(),
            symbols: vec![],
            algorithm_revision: support::revision(),
            data_revisions: vec![],
            catalogue_leaves: vec![],
            transitive: vec![],
        });
    assert!(matches!(
        read_c_native_declarations_v1(f.candidate(&e.original), &e, &req, &mut w),
        Err(CNativeDeclarationErrorV1::SemanticSignatureMismatch)
    ));
}
