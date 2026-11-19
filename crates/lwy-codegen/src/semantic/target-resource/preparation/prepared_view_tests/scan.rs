use super::super::preparation_scan_observer as observation;
use super::*;
struct ScanProbe {
    stop_after: Option<usize>,
    stop: RenderControlStateV1,
}
impl RenderControlProbeV1 for ScanProbe {
    fn poll(&self) -> RenderControlStateV1 {
        let scan = observation::poll();
        if scan.active && self.stop_after.is_some_and(|at| scan.visits >= at) {
            self.stop
        } else {
            RenderControlStateV1::Continue
        }
    }
}
fn wide_request() -> TypeEmissionRequest {
    let mut request = request();
    request.limits.type_nodes = 2048;
    request.limits.artifact_bytes = 4_000_000;
    request.limits.steps = 100_000_000;
    request.graph.nodes = (1000..2024)
        .map(|id| TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![],
        })
        .collect();
    request.graph.roots = vec![TypeId(1000)];
    request
}
#[test]
fn wide_nonopaque_scan_debits_real_inspections_and_bounds_actual_poll_gaps() {
    let request = wide_request();
    let binding = binding();
    let structural = structural(&binding);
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
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    for interval in [1, 256] {
        let probe = ScanProbe {
            stop_after: None,
            stop: RenderControlStateV1::Continue,
        };
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                .unwrap();
        let scan = observation::snapshot();
        assert!(!scan.active);
        assert_eq!(scan.visits, request.graph.nodes.len());
        assert_eq!(scan.first, Some(TypeId(1000)));
        assert_eq!(scan.last, Some(TypeId(2023)));
        assert_eq!(scan.id_sum, (1000u64..2024).sum::<u64>());
        assert_eq!(scan.uncharged, 0);
        assert_eq!(scan.last_work - scan.start, scan.visits as u64);
        assert!(scan.polls > 0);
        assert!(scan.max_gap <= interval as usize);
        drop(view);
    }
}
#[test]
fn nonopaque_scan_stop_is_observed_inside_the_real_pass() {
    let request = wide_request();
    let binding = binding();
    let structural = structural(&binding);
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
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    for interval in [1, 256] {
        for stop in [
            RenderControlStateV1::Cancelled,
            RenderControlStateV1::Invalidated,
        ] {
            let probe = ScanProbe {
                stop_after: Some(512),
                stop,
            };
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: interval,
            };
            let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
            let error =
                prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                    .err()
                    .expect("stop must be observed before the scan completes");
            assert!(matches!(
                (stop, error),
                (
                    RenderControlStateV1::Cancelled,
                    SourceTypeRenderErrorV1::Cancelled
                ) | (
                    RenderControlStateV1::Invalidated,
                    SourceTypeRenderErrorV1::Invalidated
                )
            ));
            let scan = observation::snapshot();
            assert!(scan.visits >= 512 && scan.visits < 512 + interval as usize);
            assert!(scan.visits < request.graph.nodes.len());
            assert_eq!(scan.uncharged, 0);
            assert!(scan.max_gap <= interval as usize);
            // A changed provider cannot replace the first terminal already observed.
            assert!(matches!(
                (stop, owner.poll()),
                (
                    RenderControlStateV1::Cancelled,
                    Err(SourceTypeRenderErrorV1::Cancelled)
                ) | (
                    RenderControlStateV1::Invalidated,
                    Err(SourceTypeRenderErrorV1::Invalidated)
                )
            ));
        }
    }
}
#[test]
fn one_less_cumulative_work_rejects_at_the_nonopaque_scan_boundary() {
    let request = wide_request();
    let binding = binding();
    let structural = structural(&binding);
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
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    for interval in [1, 256] {
        let probe = ScanProbe {
            stop_after: None,
            stop: RenderControlStateV1::Continue,
        };
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        let mut measuring = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        drop(
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut measuring)
                .unwrap(),
        );
        let full = observation::snapshot();
        // Expected work comes from independently authored input nodes, not unit hooks.
        let ceiling = full.start + request.graph.nodes.len() as u64 - 1;
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        owner.tighten_steps(ceiling).unwrap();
        let error =
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                .err()
                .expect("the final real inspection is outside the cumulative allowance");
        assert!(matches!(
            error,
            SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::Limit,
                ..
            })
        ));
        let limited = observation::snapshot();
        assert_eq!(limited.start, full.start);
        assert_eq!(limited.visits, request.graph.nodes.len() - 1);
        assert_eq!(limited.last, Some(TypeId(2022)));
        assert_eq!(owner.performed(), ceiling);
        assert_eq!(limited.uncharged, 0);
    }
}
