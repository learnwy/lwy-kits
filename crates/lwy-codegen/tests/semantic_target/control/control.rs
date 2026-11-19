use lwy_codegen::semantic::{render_control::*, validate::*};
use std::cell::Cell;

struct Probe {
    calls: Cell<usize>,
    state: Cell<RenderControlStateV1>,
    stop_at: usize,
}
impl Probe {
    fn continuing() -> Self {
        Self {
            calls: Cell::new(0),
            state: Cell::new(RenderControlStateV1::Continue),
            stop_at: usize::MAX,
        }
    }
    fn control(&self, interval: u32) -> SourceRenderControlV1<'_> {
        SourceRenderControlV1 {
            probe: self,
            max_work_between_polls: interval,
        }
    }
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        let calls = self.calls.get() + 1;
        self.calls.set(calls);
        if calls >= self.stop_at {
            RenderControlStateV1::Cancelled
        } else {
            self.state.get()
        }
    }
}

#[test]
fn only_intervals_one_through_256_admit_work() {
    for interval in [1, 256] {
        let probe = Probe::continuing();
        let mut work = RenderWorkV1::new(probe.control(interval), 1).unwrap();
        work.unit().unwrap();
        work.poll().unwrap();
        assert_eq!(work.performed(), 1);
    }
    for interval in [0, 257] {
        let probe = Probe::continuing();
        assert!(matches!(
            RenderWorkV1::new(probe.control(interval), 1),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            }))
        ));
        assert_eq!(probe.calls.get(), 0);
    }
}

#[test]
fn polling_gap_never_exceeds_the_selected_elementary_work_interval() {
    for interval in [1, 7, 256] {
        let probe = Probe::continuing();
        let mut work = RenderWorkV1::new(probe.control(interval), 4096).unwrap();
        let mut observed_calls = probe.calls.get();
        let mut at_previous_poll = 0;
        for _ in 0..1025 {
            let before = work.performed();
            work.unit().unwrap();
            if probe.calls.get() != observed_calls {
                assert!(before - at_previous_poll <= u64::from(interval));
                at_previous_poll = before;
                observed_calls = probe.calls.get();
            }
            assert!(work.performed() - at_previous_poll <= u64::from(interval));
        }
        work.poll().unwrap();
    }
}

#[test]
fn first_terminal_observation_is_latched_without_more_probe_calls() {
    let probe = Probe::continuing();
    let calls;
    {
        let mut work = RenderWorkV1::new(probe.control(1), 100).unwrap();
        probe.state.set(RenderControlStateV1::Cancelled);
        assert_eq!(work.poll(), Err(SourceTypeRenderErrorV1::Cancelled));
        calls = probe.calls.get();
        probe.state.set(RenderControlStateV1::Invalidated);
        assert_eq!(work.unit(), Err(SourceTypeRenderErrorV1::Cancelled));
        assert_eq!(work.poll(), Err(SourceTypeRenderErrorV1::Cancelled));
        assert_eq!(probe.calls.get(), calls);
    }
    assert_eq!(probe.calls.get(), calls);
}

#[test]
fn invalidation_is_a_distinct_channel_and_never_a_structural_limit() {
    let probe = Probe::continuing();
    let mut work = RenderWorkV1::new(probe.control(1), 0).unwrap();
    probe.state.set(RenderControlStateV1::Invalidated);
    assert_eq!(work.unit(), Err(SourceTypeRenderErrorV1::Invalidated));
}

#[test]
fn pre_rejection_poll_preserves_the_exact_rejection_or_returns_control() {
    let probe = Probe::continuing();
    let mut work = RenderWorkV1::new(probe.control(8), 100).unwrap();
    let rejection = RenderRejected {
        code: RenderRejectCode::GraphInvalid,
        issue: ValidationIssue::DanglingType,
        diagnostics: vec![],
    };
    assert_eq!(
        work.reject::<()>(rejection.clone()),
        Err(SourceTypeRenderErrorV1::Rejected(rejection.clone()))
    );
    probe.state.set(RenderControlStateV1::Cancelled);
    assert_eq!(
        work.reject::<()>(rejection),
        Err(SourceTypeRenderErrorV1::Cancelled)
    );
}

#[test]
fn long_comparison_and_hash_stop_inside_the_shared_kernel() {
    let probe = Probe {
        stop_at: 3,
        ..Probe::continuing()
    };
    let mut work = RenderWorkV1::new(probe.control(1), 10000).unwrap();
    assert_eq!(
        work.compare_bytes(&[b'x'; 1024], &[b'x'; 1024]),
        Err(SourceTypeRenderErrorV1::Cancelled)
    );
    assert!(work.performed() < 1024);

    let probe = Probe {
        stop_at: 4,
        ..Probe::continuing()
    };
    let mut work = RenderWorkV1::new(probe.control(1), 10000).unwrap();
    assert_eq!(
        render_digest_v1(&[b'x'; 1024], &mut work),
        Err(SourceTypeRenderErrorV1::Cancelled)
    );
    assert!(work.performed() < 1024);
}

#[test]
fn successful_output_and_hash_have_independently_known_bytes() {
    let probe = Probe::continuing();
    let mut work = RenderWorkV1::new(probe.control(1), 10000).unwrap();
    let mut buffer = RenderBufferV1::new(3, u64::MAX, &mut work).unwrap();
    buffer.append(b"a", 3, &mut work).unwrap();
    buffer.append(b"bc", 3, &mut work).unwrap();
    let bytes = buffer.finish(&mut work).unwrap();
    assert_eq!(bytes, b"abc");
    assert_eq!(
        render_digest_v1(&bytes, &mut work).unwrap().0,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn cancelled_output_cannot_publish_through_its_latched_work_owner() {
    let probe = Probe::continuing();
    let mut work = RenderWorkV1::new(probe.control(1), 10000).unwrap();
    let mut buffer = RenderBufferV1::new(3, 3, &mut work).unwrap();
    buffer.append(b"a", 3, &mut work).unwrap();
    probe.state.set(RenderControlStateV1::Cancelled);
    assert_eq!(
        buffer.append(b"bc", 3, &mut work),
        Err(SourceTypeRenderErrorV1::Cancelled)
    );
    let calls = probe.calls.get();
    assert_eq!(
        buffer.finish(&mut work),
        Err(SourceTypeRenderErrorV1::Cancelled)
    );
    assert_eq!(probe.calls.get(), calls);
}

#[test]
fn incomplete_or_failed_sizing_plan_never_publishes_a_prefix() {
    let probe = Probe::continuing();
    let mut work = RenderWorkV1::new(probe.control(1), 10000).unwrap();
    let mut buffer = RenderBufferV1::new(3, 3, &mut work).unwrap();
    buffer.append(b"ab", 3, &mut work).unwrap();
    assert!(matches!(
        buffer.finish(&mut work),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
    let mut buffer = RenderBufferV1::new(1, 3, &mut work).unwrap();
    buffer.append(b"a", 3, &mut work).unwrap();
    assert!(buffer.append(b"b", 3, &mut work).is_err());
    assert!(buffer.finish(&mut work).is_err());
}
