//! Existing sort regressions moved without behavioral edits.
use super::super::TargetResourceReadErrorV1 as E;
use super::Kernel;
use crate::semantic::render_control::*;
use std::cell::Cell;
fn values() -> Vec<String> {
    (0..32)
        .rev()
        .map(|n| format!("a long exact common identity / {n}"))
        .chain(["\n".into(), "\\".into(), "\"".into(), "漢".into()])
        .collect()
}
#[test]
fn task78_sort_preserves_values_and_full_canonical_order() {
    let control = SourceRenderControlV1 {
        probe: &super::super::assembly::admission::admit::Continue,
        max_work_between_polls: 1,
    };
    for mut values in [Vec::new(), vec!["one".into()], values()] {
        let mut work = RenderWorkV1::new(control, 1_000_000).unwrap();
        let mut k = Kernel {
            work: &mut work,
            bytes: 10_000_000,
        };
        let mut expected: Vec<_> = values
            .iter()
            .map(|v| (k.key(v).unwrap(), v.clone()))
            .collect();
        expected.sort_by(|a, b| a.0.cmp(&b.0));
        k.sort(&mut values, |v| v).unwrap();
        assert_eq!(
            values,
            expected.into_iter().map(|(_, v)| v).collect::<Vec<_>>()
        );
        k.sort(&mut values, |v| v).unwrap();
    }
}
#[test]
fn task78_sort_rejects_duplicate_complete_keys() {
    let control = SourceRenderControlV1 {
        probe: &super::super::assembly::admission::admit::Continue,
        max_work_between_polls: 1,
    };
    let mut work = RenderWorkV1::new(control, 1_000_000).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000_000,
    };
    assert_eq!(
        k.sort(
            &mut ["same".to_string(), "different".into(), "same".into()],
            |v| v
        ),
        Err(E::DuplicateKey)
    );
}
#[test]
fn task78_sort_latches_control_after_key_encoding() {
    struct Probe<'a> {
        units: &'a Cell<u64>,
        threshold: u64,
        stop: Cell<RenderControlStateV1>,
    }
    impl RenderControlProbeV1 for Probe<'_> {
        fn poll(&self) -> RenderControlStateV1 {
            if self.units.get() >= self.threshold {
                self.stop.get()
            } else {
                RenderControlStateV1::Continue
            }
        }
    }
    let values = values();
    let units = Cell::new(0);
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &super::super::assembly::admission::admit::Continue,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap();
    work.count_units(&units);
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000_000,
    };
    for value in &values {
        k.key(value).unwrap();
    }
    let threshold = units.get() + 1;
    for stop in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        units.set(0);
        let probe = Probe {
            units: &units,
            threshold,
            stop: Cell::new(stop),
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
            bytes: 10_000_000,
        };
        assert_eq!(k.sort(&mut values.clone(), |v| v), Err(E::Limit));
        assert!(units.get() >= threshold);
        probe.stop.set(RenderControlStateV1::Continue);
        assert!(matches!(
            (stop, work.poll()),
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
