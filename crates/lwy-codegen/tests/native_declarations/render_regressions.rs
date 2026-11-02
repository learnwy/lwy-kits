//! Public render-stage laws; neither native admission nor output bytes fund later searches.
use super::*;
use lwy_codegen::semantic::{render_control::*, target_resource::*};
use std::cell::Cell;
struct Probe {
    polls: Cell<u64>,
    cancel_at: Cell<Option<u64>>,
}
impl Probe {
    fn new() -> Self {
        Self {
            polls: Cell::new(0),
            cancel_at: Cell::new(None),
        }
    }
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        let next = self.polls.get() + 1;
        self.polls.set(next);
        if self.cancel_at.get().is_some_and(|at| next >= at) {
            RenderControlStateV1::Cancelled
        } else {
            RenderControlStateV1::Continue
        }
    }
}
struct RenderObservation {
    result: Result<(), CNativeDeclarationErrorV1>,
    units: u64,
    polls: u64,
}
fn observe(
    fixture: &Fixture,
    budget: Option<u64>,
    cancel_after_render_polls: Option<u64>,
) -> RenderObservation {
    let probe = Probe::new();
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut work = SourceTargetWorkV1::new(&fixture.request, &control, None).unwrap();
    let mut expected = fixture.expected();
    expected.requirements.input_identity = fixture.declarations.input_identity.clone();
    expected.requirements.key_inventory =
        c_source_key_inventory(&fixture.declarations, &mut work).unwrap();
    let requirements = expected.requirements.clone();
    let native = read_c_native_declarations_v1(
        fixture.candidate(&expected.original),
        &expected,
        &requirements,
        &mut work,
    )
    .unwrap();
    let selected = native.select(&requirements, &expected, &mut work).unwrap();
    let options = fixture.options(&selected, &requirements);
    let before = work.performed();
    let before_polls = probe.polls.get();
    if let Some(budget) = budget {
        work.tighten_steps(before.checked_add(budget).unwrap())
            .unwrap();
    }
    if let Some(polls) = cancel_after_render_polls {
        probe.cancel_at.set(Some(probe.polls.get() + polls));
    }
    let result = render_c_source_types(
        &fixture.request,
        &fixture.declarations,
        &options,
        &fixture.validation(),
        &mut work,
    )
    .map(|_| ());
    if matches!(result, Err(CNativeDeclarationErrorV1::Cancelled)) {
        assert!(matches!(
            work.poll(),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
    }
    RenderObservation {
        result,
        units: work.performed() - before,
        polls: probe.polls.get() - before_polls,
    }
}
#[test]
fn long_callable_widening_debits_each_parameter_and_stops_in_the_render_attempt() {
    const PARAMETERS: usize = 1024;
    const VIEWS: u32 = 8;
    let baseline = Fixture::long_callable(PARAMETERS, VIEWS);
    let funded_base = observe(&baseline, None, None);
    assert_eq!(funded_base.result, Ok(()));
    let mut widening = Fixture::long_callable(PARAMETERS, VIEWS);
    widening.declarations.types[2].widen_to = (5..5 + VIEWS).map(TypeId).collect();
    widening.declarations.input_identity = digest('e');
    let funded_widening = observe(&widening, None, None);
    assert_eq!(funded_widening.result, Ok(()));
    // An independent lower bound: every extra view must compare every parameter.
    // This is a relational law, not today's total-work count or serialized output size.
    let extra_comparisons = PARAMETERS as u64 * u64::from(VIEWS);
    assert!(funded_widening.units >= funded_base.units + extra_comparisons);
    let tight = observe(
        &widening,
        Some(funded_base.units + extra_comparisons - 1),
        None,
    );
    assert_eq!(tight.result, Err(CNativeDeclarationErrorV1::Limit));
    let cancelled = observe(
        &widening,
        None,
        Some(funded_base.polls + extra_comparisons / 2),
    );
    assert_eq!(cancelled.result, Err(CNativeDeclarationErrorV1::Cancelled));
}
