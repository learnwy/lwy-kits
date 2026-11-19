//! Paged storage must keep byte order, metering and control across page boundaries.
use super::*;
use crate::semantic::render_control::*;
use std::cell::Cell;

struct Probe(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
fn work(probe: &Probe) -> RenderWorkV1<'_> {
    RenderWorkV1::new(
        SourceRenderControlV1 {
            probe,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap()
}

#[test]
fn paged_growth_avoids_recopying_atoms_and_still_meters_exact_visits() {
    const ITEMS: usize = 4096;
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let mut paged_work = work(&probe);
    let mut seq = Sequence::new(ITEMS as u64);
    for _ in 0..ITEMS {
        seq.push(Atom::Raw(b"x"), &mut paged_work).unwrap();
    }
    let page_cost = paged_work.performed();
    let mut old_work = work(&probe);
    let mut old: Vec<Atom<'_>> = Vec::new();
    for _ in 0..ITEMS {
        if old.len() == old.capacity() {
            for _ in &old {
                old_work.unit().unwrap();
            }
        }
        old.try_reserve(1).unwrap();
        old.push(Atom::Raw(b"x"));
    }
    assert!(page_cost < old_work.performed());
    assert_eq!(seq.iter().collect::<Vec<_>>(), vec![b'x'; ITEMS]);
    let before = paged_work.performed();
    assert_eq!(seq.exact_len(&mut paged_work).unwrap(), ITEMS as u64);
    assert!(paged_work.performed() - before >= ITEMS as u64);
}

#[test]
fn matching_static_fields_are_skipped_at_a_page_boundary() {
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let mut work = work(&probe);
    let mut left = Sequence::new(10_000);
    let mut right = Sequence::new(10_000);
    for _ in 0..chunks::PAGE_ITEMS - 1 {
        left.push(Atom::Raw(b"x"), &mut work).unwrap();
        right.push(Atom::Raw(b"x"), &mut work).unwrap();
    }
    for seq in [&mut left, &mut right] {
        seq.push(
            Atom::Field {
                name: "k",
                bytes: 3,
            },
            &mut work,
        )
        .unwrap();
        seq.push(Atom::Raw(b"z"), &mut work).unwrap();
    }
    let mut a = left.iter();
    let mut b = right.iter();
    for _ in 0..chunks::PAGE_ITEMS - 1 {
        assert_eq!((a.next(), b.next()), (Some(b'x'), Some(b'x')));
    }
    assert!(a.skip_same_field(&mut b));
    assert_eq!((a.next(), b.next()), (Some(b'z'), Some(b'z')));
    assert_eq!((a.next(), b.next()), (None, None));
}

#[test]
fn page_allocation_observes_and_latches_control_before_modifying_storage() {
    for terminal in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue));
        let mut work = work(&probe);
        let mut pages = chunks::Chunks::new();
        for _ in 0..chunks::PAGE_ITEMS {
            pages.push(Atom::Raw(b"x"), &mut work).unwrap();
        }
        work.unit().unwrap();
        probe.0.set(terminal);
        assert!(matches!(
            pages.push(Atom::Raw(b"y"), &mut work),
            Err(E::Limit)
        ));
        assert_eq!(pages.iter().count(), chunks::PAGE_ITEMS);
        probe.0.set(RenderControlStateV1::Continue);
        assert!(matches!(
            (terminal, work.poll()),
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
