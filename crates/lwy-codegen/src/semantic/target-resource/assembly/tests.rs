use super::*;
use crate::semantic::{
    cleanup_observer as observer,
    graph::OriginId,
    target_resource::{
        assembly_candidate::OwnedTargetTypesCandidateV1,
        preparation::preparation_test_support::*,
    },
};
use std::cell::Cell;

struct StopAt {
    calls: Cell<usize>,
    at: Cell<usize>,
}
impl RenderControlProbeV1 for StopAt {
    fn poll(&self) -> RenderControlStateV1 {
        let next = self.calls.get() + 1;
        self.calls.set(next);
        if next >= self.at.get() {
            RenderControlStateV1::Cancelled
        } else {
            RenderControlStateV1::Continue
        }
    }
}

#[test]
fn owned_assembly_keeps_original_bytes_and_cleans_both_sides_of_take() {
    let request = request();
    let binding = binding();
    let structural = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "fixture".into(),
                revision: binding.profile.clone(),
            },
            package: NativePackageRef {
                ecosystem: PackageEcosystemV1::Npm,
                identity: "fixture".into(),
                version: "1.0.0".into(),
                content: digest(b"fixture"),
                public_entry: "fixture".into(),
            },
            module_roots: vec![],
            dependencies: vec![],
            symbol_limit: 256,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let probe = StopAt {
        calls: Cell::new(0),
        at: Cell::new(usize::MAX),
    };
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let types = TargetTypesV1 {
        rendered: RenderedTypes {
            files: vec![ArtifactFile {
                path: "fixture.ts".into(),
                kind: ArtifactKind::TargetSource,
                bytes: b"export {};".to_vec(),
                content: digest(b"export {};"),
                media_type: "text/typescript".into(),
                origin_ids: vec![OriginId(1)],
            }],
            symbols: vec![],
            alias_symbols: vec![],
            helper_requirements: vec![],
            origins: request.origins.clone(),
        },
        api: TargetTypeApiV1 {
            schema: "lwy.target-type-api".into(),
            major: 1,
            minor: 0,
            dialect: request.dialect.clone(),
            operations: vec![],
            frames: vec![],
            requirements: vec![],
        },
    };
    let closure = target_definition_closure_v1(&request, &types.api, &inputs, &control).unwrap();
    let projection = TargetResourceProjectionV1 {
        binding: binding.clone(),
        declarations: closure.declarations,
        definitions: closure.definitions,
        type_map: closure.type_map,
        layouts: vec![],
        operation_links: vec![],
        symbol_bindings: vec![],
        helper_imports: vec![],
        codec_projections: vec![],
        range_bindings: vec![],
        range_companion: None,
    };

    let mut last_poll = 0;
    for route in ["borrowed", "owned", "before", "after"] {
        probe.at.set(usize::MAX);
        let mut work = RenderWorkV1::new(control, request.limits.steps).unwrap();
        let mut k = Kernel {
            bytes: request.limits.artifact_bytes,
            work: &mut work,
        };
        observer::reset();
        let observation = observer::begin();
        if route == "borrowed" {
            let assembly = prepare_output(
                &request,
                AssemblyCandidate::Borrowed(&types),
                &projection,
                &options,
                None,
                &mut k,
            )
            .unwrap();
            assert_eq!(assembly.files[0].bytes, types.rendered.files[0].bytes);
            assert_ne!(
                assembly.files[0].bytes.as_ptr(),
                types.rendered.files[0].bytes.as_ptr()
            );
            assert!(assembly.owned.is_none());
        } else {
            let rendered = types.rendered.clone();
            let original = rendered.files[0].bytes.as_ptr();
            let candidate =
                OwnedTargetTypesCandidateV1::materialize(rendered, &types.api, None, &mut k)
                    .unwrap();
            let mut slot = Some(candidate);
            probe.calls.set(0);
            probe.at.set(match route {
                "before" => 1,
                "after" => last_poll,
                _ => usize::MAX,
            });
            let result = prepare_output(
                &request,
                AssemblyCandidate::Owned(&mut slot),
                &projection,
                &options,
                None,
                &mut k,
            );
            match route {
                "owned" => {
                    let assembly = result.unwrap();
                    last_poll = probe.calls.get();
                    assert!(assembly.owned.is_some());
                    assert_eq!(assembly.files[0].bytes.as_ptr(), original);
                    assert!(slot.is_none());
                }
                "before" => {
                    assert!(matches!(result, Err(E::Limit)));
                    assert!(slot.is_some());
                }
                _ => {
                    assert!(matches!(result, Err(E::Limit)));
                    assert!(slot.is_none());
                }
            }
        }
        drop(observation);
        assert_eq!(observer::live_delta(), 0, "{route}");
    }
}
