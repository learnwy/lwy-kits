//! Size proofs must accept all valid near-bound values and keep exact output.
use super::super::super::wire::codec::wire_write;
use super::super::wire_compare;
use super::*;
use crate::semantic::render_control::*;
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn work(steps: u64) -> RenderWorkV1<'static> {
    RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        },
        steps,
    )
    .unwrap()
}
#[test]
fn canonical_comparison_size_proof_accepts_far_values_without_payload_sizing_and_matches_byte_codec()
 {
    let text = "x".repeat(4096);
    let mut budget = work(100);
    let sequence = wire_write::sequence(&text, 1_000_000, &mut budget).unwrap();
    assert!(budget.performed() < text.len() as u64);
    let mut complete = work(1_000_000);
    let expected = wire_write::encode(&text, 1_000_000, &mut complete).unwrap();
    assert_eq!(sequence.iter().collect::<Vec<_>>(), expected);
    let mut old = work(100);
    assert!(matches!(
        wire_write::encode(&text, 1_000_000, &mut old),
        Err(E::Limit)
    ));
}
#[test]
fn canonical_comparison_size_proof_falls_back_once_and_never_rejects_valid_near_bounds() {
    let mut budget = work(1_000_000);
    let mut seq = Sequence::new(10);
    seq.push(Atom::Text("a"), &mut budget).unwrap();
    assert!(matches!(seq.size, SizeProof::Upper(_)));
    seq.push(Atom::Text("b"), &mut budget).unwrap();
    assert!(matches!(seq.size, SizeProof::Exact(6)));
    seq.push(Atom::Text("cc"), &mut budget).unwrap();
    assert!(matches!(seq.size, SizeProof::Exact(10)));
    assert!(matches!(
        seq.push(Atom::Raw(b","), &mut budget),
        Err(E::Limit)
    ));
    for text in [
        "x".repeat(100),
        (0..32).map(char::from).collect::<String>(),
        "漢😀\"\\".into(),
        String::new(),
    ] {
        let expected = wire_write::encode(&text, 1_000_000, &mut budget).unwrap();
        let seq = wire_write::sequence(&text, expected.len() as u64, &mut budget).unwrap();
        assert_eq!(seq.iter().collect::<Vec<_>>(), expected);
        assert!(matches!(
            wire_write::sequence(&text, expected.len() as u64 - 1, &mut budget),
            Err(E::Limit)
        ));
    }
}
#[test]
fn canonical_comparison_size_proof_full_domain_numeric_and_mixed_prefix_lengths_are_safe() {
    let mut budget = work(1_000_000);
    for atom in [
        Atom::Unsigned(0),
        Atom::Unsigned(u64::MAX),
        Atom::Editor(i32::MIN),
        Atom::Editor(i32::MAX),
    ] {
        let exact = atom.cursor().collect::<Vec<_>>();
        assert!(atom.upper_bound().unwrap() >= exact.len() as u64);
        let mut seq = Sequence::new(exact.len() as u64);
        seq.push(atom, &mut budget).unwrap();
        assert_eq!(seq.iter().collect::<Vec<_>>(), exact);
    }
    let mut seq = Sequence::new(6);
    seq.push(Atom::Raw(b"["), &mut budget).unwrap();
    seq.push(Atom::Text("漢"), &mut budget).unwrap();
    assert!(matches!(seq.size, SizeProof::Exact(6)));
}
#[test]
fn canonical_comparison_size_proof_exact_fallback_keeps_control_and_per_value_limits() {
    use std::cell::Cell;
    struct Probe {
        calls: Cell<u64>,
        stop: u64,
        state: RenderControlStateV1,
    }
    impl RenderControlProbeV1 for Probe {
        fn poll(&self) -> RenderControlStateV1 {
            let now = self.calls.get() + 1;
            self.calls.set(now);
            if now >= self.stop {
                self.state
            } else {
                RenderControlStateV1::Continue
            }
        }
    }
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let probe = Probe {
            calls: Cell::new(0),
            stop: 4,
            state,
        };
        let mut budget = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
            10000,
        )
        .unwrap();
        let text = "x".repeat(100);
        let mut seq = Sequence::new(102);
        assert!(matches!(
            seq.push(Atom::Text(&text), &mut budget),
            Err(E::Limit)
        ));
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
    let mut budget = work(1_000_000);
    assert!(matches!(
        wire_compare::equal(&"a".to_string(), &"x".repeat(100), 50, &mut budget),
        Err(E::Limit)
    ));
}
