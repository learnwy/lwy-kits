#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{render_control::*, target_resource::*, validate::*};
use support::*;
struct Continue;
struct Cancelled;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
impl RenderControlProbeV1 for Cancelled {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Cancelled
    }
}
#[repr(C)]
struct Overlap {
    live: Continue,
    stopped: Cancelled,
}
#[test]
fn overlapping_zst_probes_and_copied_controls_cannot_replace_the_borrowed_control() {
    let probes = Overlap {
        live: Continue,
        stopped: Cancelled,
    };
    let live: &dyn RenderControlProbeV1 = &probes.live;
    let stopped: &dyn RenderControlProbeV1 = &probes.stopped;
    assert!(std::ptr::addr_eq(live, stopped));
    let (request, types, projection) = fixture(None);
    let structural = composition_options(&request, &projection);
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let options = SourceTargetRenderOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &inputs,
        control: SourceRenderControlV1 {
            probe: live,
            max_work_between_polls: 1,
        },
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let mut work = SourceTargetWorkV1::new(&request, &options.control, None).unwrap();
    for control in [
        SourceRenderControlV1 {
            probe: stopped,
            max_work_between_polls: 1,
        },
        options.control,
        SourceRenderControlV1 {
            max_work_between_polls: 256,
            ..options.control
        },
    ] {
        let replacement = SourceTargetRenderOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &projection.binding,
            resource_inputs: &inputs,
            control,
        };
        assert!(matches!(
            assemble_source_target_types_with_work_v1(
                &request,
                &types,
                &projection,
                &replacement,
                &validation,
                &mut work,
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            }))
        ));
    }
    let output = assemble_source_target_types_with_work_v1(
        &request,
        &types,
        &projection,
        &options,
        &validation,
        &mut work,
    )
    .unwrap();
    assert_eq!(output.binding(), &projection.binding);
    assert_eq!(output.read(&options.control).unwrap().api, types.api);
}
