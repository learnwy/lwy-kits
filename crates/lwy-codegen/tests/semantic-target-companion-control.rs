#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{range_protocol::*, render_control::*, target_resource::*};
use std::cell::Cell;
use support::*;
struct Stop {
    calls: Cell<u64>,
    at: Cell<u64>,
    state: Cell<RenderControlStateV1>,
}
impl RenderControlProbeV1 for Stop {
    fn poll(&self) -> RenderControlStateV1 {
        self.calls.set(self.calls.get() + 1);
        if self.calls.get() >= self.at.get() {
            self.state.get()
        } else {
            RenderControlStateV1::Continue
        }
    }
}
#[test]
fn every_real_companion_poll_including_encoding_and_hashing_preserves_terminal_state() {
    let (request, types, _, _, _) = range_fixture();
    let mut api = range_module_api_v1(&types.rendered).unwrap();
    // Keep an actual Range entry and enough bytes for in-hash interval256 polls.
    // Exhaust all observation positions; no copied implementation offsets or
    // poll-derived work budget stand in for the meter's own elementary ledger.
    api.ranges[0].operations.clear();
    api.ranges[0].identity.declaration.declaration_path = vec!["x".repeat(512)];
    for interval in [1, 256] {
        let probe = Stop {
            calls: Cell::new(0),
            at: Cell::new(u64::MAX),
            state: Cell::new(RenderControlStateV1::Continue),
        };
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        probe.calls.set(0);
        let artifact = range_module_artifact_with_work_v1(&api, "range.json", &mut work).unwrap();
        assert!(artifact.bytes.len() > 256);
        assert_eq!(artifact.content, digest(&artifact.bytes));
        let polls = probe.calls.get();
        for state in [
            RenderControlStateV1::Cancelled,
            RenderControlStateV1::Invalidated,
        ] {
            for at in 1..=polls {
                probe.at.set(u64::MAX);
                probe.calls.set(0);
                {
                    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
                    probe.calls.set(0);
                    probe.at.set(at);
                    probe.state.set(state);
                    let expected = if state == RenderControlStateV1::Cancelled {
                        SourceTypeRenderErrorV1::Cancelled
                    } else {
                        SourceTypeRenderErrorV1::Invalidated
                    };
                    assert_eq!(
                        range_module_artifact_with_work_v1(&api, "range.json", &mut work),
                        Err(expected.clone())
                    );
                    assert_eq!(probe.calls.get(), at);
                    probe
                        .state
                        .set(if state == RenderControlStateV1::Cancelled {
                            RenderControlStateV1::Invalidated
                        } else {
                            RenderControlStateV1::Cancelled
                        });
                    assert_eq!(
                        range_module_artifact_with_work_v1(&api, "", &mut work),
                        Err(expected)
                    );
                }
                assert_eq!(
                    probe.calls.get(),
                    at,
                    "neither rejection nor disposal repolls a terminal owner"
                );
            }
        }
    }
}
#[test]
fn companion_bytes_and_reader_stay_compatible_for_both_poll_intervals() {
    let (request, mut types, _, _, _) = range_fixture();
    let api = range_module_api_v1(&types.rendered).unwrap();
    let path = "lwy.range.module.v1.json";
    let expected = range_module_artifact_v1(&api, path, &request.limits).unwrap();
    for interval in [1, 256] {
        let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let artifact = range_module_artifact_with_work_v1(&api, path, &mut work).unwrap();
        assert_eq!(artifact, expected);
        *types.rendered.files.last_mut().unwrap() = artifact;
        assert_eq!(range_module_api_v1(&types.rendered).unwrap(), api);
        assert!(range_module_artifact_with_work_v1(&api, "", &mut work).is_err());
        let large = "a".repeat(4096);
        assert_eq!(
            work.compare_bytes(large.as_bytes(), large.as_bytes())
                .unwrap(),
            std::cmp::Ordering::Equal
        );
    }
    let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    for interval in [0, 257] {
        assert!(
            SourceTargetWorkV1::new(
                &request,
                &SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: interval,
                },
                None
            )
            .is_err()
        );
    }
    let empty = RangeModuleApiV1 { ranges: vec![] };
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert_eq!(
        range_module_artifact_with_work_v1(&empty, path, &mut work).unwrap(),
        range_module_artifact_v1(&empty, path, &request.limits).unwrap()
    );
}
#[test]
fn pending_companion_path_rejection_observes_the_original_control() {
    let (request, _, _) = fixture(None);
    let api = RangeModuleApiV1 { ranges: vec![] };
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let probe = Stop {
            calls: Cell::new(0),
            at: Cell::new(u64::MAX),
            state: Cell::new(state),
        };
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        probe.calls.set(0);
        probe.at.set(2); // Entry continues; the pending-rejection poll stops.
        let expected = if state == RenderControlStateV1::Cancelled {
            SourceTypeRenderErrorV1::Cancelled
        } else {
            SourceTypeRenderErrorV1::Invalidated
        };
        assert_eq!(
            range_module_artifact_with_work_v1(&api, "", &mut work),
            Err(expected)
        );
    }
}
