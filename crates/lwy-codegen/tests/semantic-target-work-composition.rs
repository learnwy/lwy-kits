#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{
    range_protocol::*, render_control::*, target_resource::*, validate::*,
};
use std::cell::Cell;
use support::*;
fn limited<T>(result: Result<T, SourceTypeRenderErrorV1>) {
    assert!(matches!(
        result,
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::Limit,
            ..
        }))
    ));
}
#[test]
fn phases_fit_separately_but_the_shared_total_cannot_publish_an_owner() {
    let (request, types, projection) = fixture(None);
    let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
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
        control,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let mut measuring = SourceTargetWorkV1::new(&request, &options.control, None).unwrap();
    for _ in 0..513 {
        measuring.unit().unwrap();
    }
    target_definition_closure_with_work_v1(&request, &types.api, &inputs, &mut measuring).unwrap();
    let allocation = measuring.performed();
    let mut allocation_only = SourceTargetWorkV1::new(&request, &options.control, None).unwrap();
    target_definition_closure_with_work_v1(&request, &types.api, &inputs, &mut allocation_only)
        .unwrap();
    assert_eq!(allocation, allocation_only.performed() + 513);
    let api = RangeModuleApiV1 { ranges: vec![] };
    range_module_artifact_with_work_v1(&api, "range.json", &mut measuring).unwrap();
    let companion = measuring.performed() - allocation;
    let before_resource = measuring.performed();
    target_type_resource_with_work_v1(&request, &types, &projection, &mut measuring).unwrap();
    let resource = measuring.performed() - before_resource;
    let before_assembly = measuring.performed();
    drop(
        assemble_source_target_types_with_work_v1(
            &request,
            &types,
            &projection,
            &options,
            &validation,
            &mut measuring,
        )
        .unwrap(),
    );
    let assembly = measuring.performed() - before_assembly;
    let ceiling = measuring.performed() - 1;
    assert!(
        allocation < ceiling && companion < ceiling && resource < ceiling && assembly < ceiling
    );
    // Each phase succeeds under this same admitted total, in a separate call.
    for phase in 0..4 {
        let mut separate = SourceTargetWorkV1::new(&request, &options.control, None).unwrap();
        separate.tighten_steps(ceiling).unwrap();
        match phase {
            0 => {
                target_definition_closure_with_work_v1(
                    &request,
                    &types.api,
                    &inputs,
                    &mut separate,
                )
                .unwrap();
                assert_eq!(separate.performed() + 513, allocation);
            }
            1 => {
                range_module_artifact_with_work_v1(&api, "range.json", &mut separate).unwrap();
                assert_eq!(separate.performed(), companion);
            }
            2 => {
                target_type_resource_with_work_v1(&request, &types, &projection, &mut separate)
                    .unwrap();
                assert_eq!(separate.performed(), resource);
            }
            _ => {
                drop(
                    assemble_source_target_types_with_work_v1(
                        &request,
                        &types,
                        &projection,
                        &options,
                        &validation,
                        &mut separate,
                    )
                    .unwrap(),
                );
                assert_eq!(separate.performed(), assembly);
            }
        }
    }
    let mut composed = SourceTargetWorkV1::new(&request, &options.control, None).unwrap();
    composed.tighten_steps(ceiling).unwrap();
    for _ in 0..513 {
        composed.unit().unwrap();
    }
    target_definition_closure_with_work_v1(&request, &types.api, &inputs, &mut composed).unwrap();
    range_module_artifact_with_work_v1(&api, "range.json", &mut composed).unwrap();
    target_type_resource_with_work_v1(&request, &types, &projection, &mut composed).unwrap();
    limited(assemble_source_target_types_with_work_v1(
        &request,
        &types,
        &projection,
        &options,
        &validation,
        &mut composed,
    ));
}
#[test]
fn mismatched_request_control_and_attempted_budget_widening_cannot_publish() {
    let (request, types, projection) = fixture(None);
    let mut replacement = request.clone();
    replacement.limits.steps = u64::MAX;
    let first = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let other = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &first,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(matches!(
        target_type_resource_with_work_v1(&replacement, &types, &projection, &mut owner),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
    let structural = composition_options(&request, &projection);
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    for mismatch in [
        SourceRenderControlV1 {
            probe: &other,
            ..control
        },
        SourceRenderControlV1 {
            max_work_between_polls: 256,
            ..control
        },
    ] {
        let options = SourceTargetRenderOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &projection.binding,
            resource_inputs: &inputs,
            control: mismatch,
        };
        assert!(matches!(
            assemble_source_target_types_with_work_v1(
                &request,
                &types,
                &projection,
                &options,
                &validation,
                &mut owner,
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            }))
        ));
    }
    owner.tighten_steps(2).unwrap();
    owner.unit().unwrap();
    owner.tighten_steps(u64::MAX).unwrap();
    owner.unit().unwrap();
    limited(owner.unit());
    first.0.set(RenderControlStateV1::Cancelled);
    assert_eq!(owner.poll(), Err(SourceTypeRenderErrorV1::Cancelled));
    let polls = first.1.get();
    first.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        target_type_resource_with_work_v1(&replacement, &types, &projection, &mut owner),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    assert_eq!(first.1.get(), polls);
}
