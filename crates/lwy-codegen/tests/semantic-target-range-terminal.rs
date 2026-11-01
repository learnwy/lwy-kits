#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{
    range_protocol::*, render_control::*, target_resource::*, validate::*,
};
use std::cell::Cell;
use support::*;
fn error(state: RenderControlStateV1) -> SourceTypeRenderErrorV1 {
    match state {
        RenderControlStateV1::Cancelled => SourceTypeRenderErrorV1::Cancelled,
        RenderControlStateV1::Invalidated => SourceTypeRenderErrorV1::Invalidated,
        RenderControlStateV1::Continue => unreachable!("terminal test state"),
    }
}
fn other(state: RenderControlStateV1) -> RenderControlStateV1 {
    if state == RenderControlStateV1::Cancelled {
        RenderControlStateV1::Invalidated
    } else {
        RenderControlStateV1::Cancelled
    }
}
#[test]
fn constructor_retains_range_terminal_before_fresh_poll_but_validates_interval_first() {
    for interval in [1, 256] {
        for retained in [
            RenderControlStateV1::Cancelled,
            RenderControlStateV1::Invalidated,
        ] {
            let (request, _, projection, declaration, integers) = range_fixture();
            let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: interval,
            };
            let validation = RenderValidationContext {
                semantics: request.graph.semantics.clone(),
                opaque_declarations: vec![],
            };
            let context = RangeValidationContextV1 {
                validation: &validation,
                range_declaration: &declaration,
                integer_declarations: &integers,
                approved_bindings: &projection.range_bindings,
            };
            let range =
                validate_range_source_request_v1(&request, &context, &projection.binding, &control)
                    .unwrap();
            probe.0.set(retained);
            assert_eq!(range.read(&control).map(|_| ()), Err(error(retained)));
            probe.0.set(other(retained));
            let polls = probe.1.get();
            assert_eq!(
                SourceTargetWorkV1::new(&request, &control, Some(&range)).map(|_| ()),
                Err(error(retained))
            );
            for invalid in [0, 257] {
                let control = SourceRenderControlV1 {
                    max_work_between_polls: invalid,
                    ..control
                };
                assert!(matches!(
                    SourceTargetWorkV1::new(&request, &control, Some(&range)),
                    Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                        code: RenderRejectCode::ContractMismatch,
                        issue: ValidationIssue::Limits,
                        ..
                    }))
                ));
            }
            assert_eq!(
                probe.1.get(),
                polls,
                "no fresh observation replaces the retained stop"
            );
        }
    }
}
#[test]
fn every_work_path_and_shared_stage_preserves_the_first_retained_terminal() {
    for interval in [1, 256] {
        for retained in [
            RenderControlStateV1::Cancelled,
            RenderControlStateV1::Invalidated,
        ] {
            for work_stopped_first in [false, true] {
                for operation in 0..14 {
                    let (request, types, projection, declaration, integers) = range_fixture();
                    let probe =
                        CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
                    let control = SourceRenderControlV1 {
                        probe: &probe,
                        max_work_between_polls: interval,
                    };
                    let validation = RenderValidationContext {
                        semantics: request.graph.semantics.clone(),
                        opaque_declarations: vec![],
                    };
                    let context = RangeValidationContextV1 {
                        validation: &validation,
                        range_declaration: &declaration,
                        integer_declarations: &integers,
                        approved_bindings: &projection.range_bindings,
                    };
                    let range = validate_range_source_request_v1(
                        &request,
                        &context,
                        &projection.binding,
                        &control,
                    )
                    .unwrap();
                    let structural = composition_options(&request, &projection);
                    let inputs = TargetResourceInputsV1 {
                        declarations: projection.declarations.clone(),
                        support_types: vec![],
                    };
                    let options = SourceTargetRenderOptionsV1 {
                        internal_hasher: None,
                        structural: &structural,
                        binding: &projection.binding,
                        resource_inputs: &inputs,
                        control,
                    };
                    let polls = {
                        let mut work =
                            SourceTargetWorkV1::new(&request, &options.control, Some(&range))
                                .unwrap();
                        let mut buffer = work.buffer(1).unwrap();
                        if operation == 8 {
                            work.append(&mut buffer, b"x").unwrap();
                        }
                        let expected = if work_stopped_first {
                            probe.0.set(other(retained));
                            assert_eq!(work.poll(), Err(error(other(retained))));
                            other(retained)
                        } else {
                            retained
                        };
                        probe.0.set(retained);
                        assert_eq!(range.read(&control).map(|_| ()), Err(error(retained)));
                        probe.0.set(other(retained));
                        let polls = probe.1.get();
                        let spent = work.performed();
                        assert!(std::ptr::eq(work.request(), &request));
                        let result = match operation {
                            0 => work.unit(),
                            1 => work.poll(),
                            2 => work.reject::<()>(RenderRejected {
                                code: RenderRejectCode::Limit,
                                issue: ValidationIssue::Steps,
                                diagnostics: vec![],
                            }),
                            3 => work.tighten_steps(0),
                            4 => work.admit_items(u64::MAX),
                            5 => work.compare_bytes(b"a", b"b").map(|_| ()),
                            6 => work.buffer(0).map(|_| ()),
                            7 => work.append(&mut buffer, b"x"),
                            8 => work.finish(buffer).map(|_| ()),
                            9 => work.digest(b"x").map(|_| ()),
                            10 => target_definition_closure_with_work_v1(
                                &request, &types.api, &inputs, &mut work,
                            )
                            .map(|_| ()),
                            11 => range_module_artifact_with_work_v1(
                                &RangeModuleApiV1 { ranges: vec![] },
                                "range.json",
                                &mut work,
                            )
                            .map(|_| ()),
                            12 => target_type_resource_with_work_v1(
                                &request,
                                &types,
                                &projection,
                                &mut work,
                            )
                            .map(|_| ()),
                            _ => assemble_source_target_types_with_work_v1(
                                &request,
                                &types,
                                &projection,
                                &options,
                                &validation,
                                &mut work,
                            )
                            .map(|_| ()),
                        };
                        assert_eq!(result, Err(error(expected)), "operation {operation}");
                        assert_eq!(work.performed(), spent);
                        polls
                    };
                    assert_eq!(probe.1.get(), polls, "no new observation or disposal poll");
                }
            }
        }
    }
}
#[test]
fn failed_buffer_cannot_replace_a_terminal_already_latched_without_range() {
    for retained in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        for finish in [false, true] {
            for latch_first in [false, true] {
                let (request, _, _) = fixture(None);
                let probe =
                    CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
                let control = SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: 256,
                };
                let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
                let mut buffer = work.buffer(0).unwrap();
                assert!(matches!(
                    work.append(&mut buffer, b"x"),
                    Err(SourceTypeRenderErrorV1::Rejected(_))
                ));
                probe.0.set(retained);
                if latch_first {
                    assert_eq!(work.poll(), Err(error(retained)));
                    probe.0.set(other(retained));
                }
                let polls = probe.1.get();
                let result = if finish {
                    work.finish(buffer).map(|_| ())
                } else {
                    work.append(&mut buffer, b"x")
                };
                assert_eq!(result, Err(error(retained)));
                if latch_first {
                    assert_eq!(probe.1.get(), polls);
                } else {
                    assert!(
                        probe.1.get() > polls,
                        "a pending buffer error must still poll"
                    );
                }
                let polls = probe.1.get();
                probe.0.set(other(retained));
                assert_eq!(work.poll(), Err(error(retained)));
                assert_eq!(probe.1.get(), polls);
            }
        }
    }
}
