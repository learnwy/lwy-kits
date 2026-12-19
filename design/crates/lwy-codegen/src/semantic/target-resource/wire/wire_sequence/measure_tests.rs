//! Exact-size and fallback scans must meter and poll after sequence construction.
use super::*;
use crate::semantic::render_control::*;
use std::cell::Cell;

const ROWS: usize = 16;
const ROW: &str = "{\"k\":0},\"k\",";

struct Probe {
    state: Cell<RenderControlStateV1>,
    calls: Cell<u64>,
    stop_at: Cell<Option<u64>>,
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.calls.set(self.calls.get() + 1);
        if self.stop_at.get().is_some_and(|at| self.calls.get() >= at) {
            self.state.get()
        } else {
            RenderControlStateV1::Continue
        }
    }
}
fn probe() -> Probe {
    Probe {
        state: Cell::new(RenderControlStateV1::Continue),
        calls: Cell::new(0),
        stop_at: Cell::new(None),
    }
}
fn work(probe: &Probe, steps: u64) -> RenderWorkV1<'_> {
    RenderWorkV1::new(
        SourceRenderControlV1 {
            probe,
            max_work_between_polls: 1,
        },
        steps,
    )
    .unwrap()
}
fn prefix(work: &mut RenderWorkV1<'_>, limit: u64) -> Sequence<'static> {
    let mut seq = Sequence::new(limit);
    seq.push(Atom::Raw(b"["), work).unwrap();
    for _ in 0..ROWS {
        seq.push(Atom::Raw(b"{"), work).unwrap();
        seq.push(
            Atom::RecordField {
                name: "k",
                bytes: 3,
                comma: false,
            },
            work,
        )
        .unwrap();
        seq.push(Atom::Raw(b"0},"), work).unwrap();
        seq.push(
            Atom::Field {
                name: "k",
                bytes: 3,
            },
            work,
        )
        .unwrap();
        seq.push(Atom::Raw(b","), work).unwrap();
    }
    assert!(matches!(seq.size, SizeProof::Upper(_)));
    seq
}
fn expected(suffix: &str) -> String {
    format!("[{}{}]", ROW.repeat(ROWS), suffix)
}
fn full(work: &mut RenderWorkV1<'_>) -> Sequence<'static> {
    let mut seq = prefix(work, expected("0").len() as u64);
    seq.push(Atom::Raw(b"0]"), work).unwrap();
    seq
}
fn fallback(work: &mut RenderWorkV1<'_>) -> Sequence<'static> {
    prefix(work, expected("\"a\"").len() as u64)
}

#[test]
fn exact_constant_scan_requires_work_after_a_valid_construction() {
    let continuing = probe();
    let mut baseline = work(&continuing, 1_000_000);
    let mut complete = full(&mut baseline);
    let constructed = baseline.performed();
    let bytes = expected("0").into_bytes();
    assert_eq!(complete.iter().collect::<Vec<_>>(), bytes);
    assert_eq!(
        complete.exact_len(&mut baseline).unwrap(),
        bytes.len() as u64
    );
    let mut bounded = work(&continuing, constructed + ROWS as u64);
    let mut seq = full(&mut bounded);
    assert_eq!(bounded.performed(), constructed);
    assert!(matches!(seq.exact_len(&mut bounded), Err(E::Limit)));
}

#[test]
fn fallback_constant_scan_requires_work_after_a_valid_prefix() {
    let continuing = probe();
    let mut baseline = work(&continuing, 1_000_000);
    let mut complete = fallback(&mut baseline);
    let constructed = baseline.performed();
    complete.push(Atom::Text("a"), &mut baseline).unwrap();
    assert!(matches!(complete.size, SizeProof::Exact(_)));
    complete.push(Atom::Raw(b"]"), &mut baseline).unwrap();
    assert_eq!(
        complete.iter().collect::<Vec<_>>(),
        expected("\"a\"").as_bytes()
    );
    let mut bounded = work(&continuing, constructed + ROWS as u64);
    let mut seq = fallback(&mut bounded);
    assert_eq!(bounded.performed(), constructed);
    assert!(matches!(
        seq.push(Atom::Text("a"), &mut bounded),
        Err(E::Limit)
    ));
}

#[test]
fn exact_and_fallback_scans_poll_and_latch_first_terminal_after_construction() {
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        for is_fallback in [false, true] {
            let probe = probe();
            let mut budget = work(&probe, 1_000_000);
            let mut seq = if is_fallback {
                fallback(&mut budget)
            } else {
                full(&mut budget)
            };
            budget.poll().unwrap();
            let before = probe.calls.get();
            probe.state.set(state);
            // The constant prefix is much longer than the fallback payload.
            // A payload-only poll cannot satisfy this threshold.
            probe.stop_at.set(Some(before + ROWS as u64));
            let result = if is_fallback {
                seq.push(Atom::Text("a"), &mut budget)
            } else {
                seq.exact_len(&mut budget).map(|_| ())
            };
            assert!(matches!(result, Err(E::Limit)));
            assert!(probe.calls.get() > before);
            probe.state.set(RenderControlStateV1::Continue);
            assert!(matches!(
                (state, budget.poll()),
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
