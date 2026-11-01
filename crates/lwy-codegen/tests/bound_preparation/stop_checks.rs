use super::super::*;
use super::checks::facts;
use lwy_codegen::semantic::target_types::*;

struct StopAt {
    calls: Cell<usize>,
    at: usize,
    stop: RenderControlStateV1,
}
impl RenderControlProbeV1 for StopAt {
    fn poll(&self) -> RenderControlStateV1 {
        let call = self.calls.get() + 1;
        self.calls.set(call);
        if call >= self.at {
            self.stop
        } else {
            RenderControlStateV1::Continue
        }
    }
}
#[test]
fn preparation_first_middle_last_stops_and_prior_work_cannot_be_reset() {
    let f = PlanFixture::new(false);
    f.with_inputs(|input| {
        let facts = facts(input);
        let structural = TargetRenderOptionsV1 {
            package: f.package.clone(),
            bindings: vec![f.plan.instances[0].selection.clone()],
            opaque: vec![],
            layouts: vec![],
        };
        let resource_inputs = TargetResourceInputsV1 {
            declarations: f.projection.declarations.clone(),
            support_types: vec![],
        };
        let validation = RenderValidationContext {
            semantics: f.request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        let context = TargetBindingPreContextV1 {
            internal_hasher: None,
            request: &f.request,
            structural: &structural,
            binding: &f.projection.binding,
            resource_inputs: &resource_inputs,
            validation: &validation,
            facts: &facts,
            artifact_path: "binding.json",
        };
        for interval in [1, 256] {
            let baseline = StopAt {
                calls: Cell::new(0),
                at: usize::MAX,
                stop: RenderControlStateV1::Continue,
            };
            let control = SourceRenderControlV1 {
                probe: &baseline,
                max_work_between_polls: interval,
            };
            let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
            work.unit().unwrap();
            drop(prepare_target_binding_plan_with_work_v1(&f.plan, &context, &mut work).unwrap());
            let cost = work.performed();
            let calls = baseline.calls.get();
            for at in [1, calls / 2, calls] {
                for stop in [
                    RenderControlStateV1::Cancelled,
                    RenderControlStateV1::Invalidated,
                ] {
                    let probe = StopAt {
                        calls: Cell::new(0),
                        at,
                        stop,
                    };
                    let control = SourceRenderControlV1 {
                        probe: &probe,
                        max_work_between_polls: interval,
                    };
                    let result = SourceTargetWorkV1::new(&f.request, &control, None).and_then(
                        |mut owner| {
                            owner.unit()?;
                            prepare_target_binding_plan_with_work_v1(&f.plan, &context, &mut owner)
                        },
                    );
                    assert!(matches!(
                        (stop, result),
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
            let mut exhausted = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
            exhausted.unit().unwrap();
            exhausted.tighten_steps(cost - 1).unwrap();
            assert!(
                prepare_target_binding_plan_with_work_v1(&f.plan, &context, &mut exhausted)
                    .is_err()
            );
        }
    });
}
