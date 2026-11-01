#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{render_control::*, target_resource::*, target_types::*, validate::*};
use std::cell::Cell;
use support::*;
struct Probe {
    state: Cell<RenderControlStateV1>,
    calls: Cell<usize>,
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.calls.set(self.calls.get() + 1);
        self.state.get()
    }
}
#[test]
fn source_output_has_a_complete_resource_and_a_controlled_post_success_read() {
    let (request, types, projection) = fixture(None);
    let probe = Probe {
        state: Cell::new(RenderControlStateV1::Continue),
        calls: Cell::new(0),
    };
    let package = NativePackageRef {
        ecosystem: PackageEcosystemV1::Npm,
        identity: "fixture".into(),
        version: "1.0.0".into(),
        content: digest(b"fixture package"),
        public_entry: "fixture".into(),
    };
    let structural = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "fixture".into(),
                revision: projection.binding.profile.clone(),
            },
            package,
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
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let options = SourceTargetRenderOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &inputs,
        control,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let owner =
        assemble_source_target_types_v1(&request, &types, &projection, &options, &validation, None)
            .unwrap();
    let output = owner.read(&control).unwrap();
    let resource = output
        .rendered
        .files
        .iter()
        .find(|file| file.path == "lwy.target-type-resource.v1.json")
        .unwrap();
    let admission = admission(resource, projection.binding.clone(), request.limits.clone());
    let reader = read_target_type_resource_v1(
        &resource.bytes,
        &admission,
        &Bundle(output.rendered.files.clone()),
    )
    .unwrap();
    assert_eq!(reader.binding(), owner.binding());
    probe.state.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        owner.read(&control),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
    let calls = probe.calls.get();
    drop(owner);
    assert_eq!(
        probe.calls.get(),
        calls,
        "disposal must not invoke the probe"
    );
}
