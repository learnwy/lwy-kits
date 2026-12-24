use super::*;
use crate::semantic::render_control::*;
use std::cell::Cell;
#[test]
fn validated_matching_latches_control_during_cached_lookup() {
    struct Continue;
    impl RenderControlProbeV1 for Continue {
        fn poll(&self) -> RenderControlStateV1 {
            RenderControlStateV1::Continue
        }
    }
    struct Probe<'a> {
        units: &'a Cell<u64>,
        threshold: u64,
        state: RenderControlStateV1,
    }
    impl RenderControlProbeV1 for Probe<'_> {
        fn poll(&self) -> RenderControlStateV1 {
            if self.units.get() >= self.threshold {
                self.state
            } else {
                RenderControlStateV1::Continue
            }
        }
    }
    let values = vec!["a".to_string(), "b".to_string()];
    let units = Cell::new(0);
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap();
    work.count_units(&units);
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    drop(k.ordered_keys(&values, |v| v).unwrap());
    let threshold = units.get() + 1;
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        units.set(0);
        let probe = Probe {
            units: &units,
            threshold,
            state,
        };
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
            1_000_000,
        )
        .unwrap();
        work.count_units(&units);
        let mut k = Kernel {
            work: &mut work,
            bytes: 1_000_000,
        };
        let cache = k.ordered_keys(&values, |v| v).unwrap();
        assert!(matches!(cache.find(cache.key(0), &mut k), Err(E::Limit)));
        assert!(matches!(
            (state, k.work.poll()),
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
