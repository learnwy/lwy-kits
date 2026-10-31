//! Test-only real inspection observations, independent of Work's unit counter.
use crate::semantic::graph::TypeId;
use std::cell::Cell;
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Scan {
    pub(super) active: bool,
    pub(super) start: u64,
    pub(super) last_work: u64,
    pub(super) visits: usize,
    pub(super) first: Option<TypeId>,
    pub(super) last: Option<TypeId>,
    pub(super) id_sum: u64,
    pub(super) uncharged: usize,
    pub(super) polls: usize,
    pub(super) since_poll: usize,
    pub(super) max_gap: usize,
}
thread_local! { static SCAN: Cell<Scan> = Cell::new(Scan::default()); }
pub(super) struct Inspection;
impl Drop for Inspection {
    fn drop(&mut self) {
        SCAN.with(|state| {
            let mut scan = state.get();
            scan.max_gap = scan.max_gap.max(scan.since_poll);
            scan.active = false;
            state.set(scan);
        });
    }
}
pub(super) fn begin(performed: u64) -> Inspection {
    SCAN.with(|state| {
        state.set(Scan {
            active: true,
            start: performed,
            last_work: performed,
            ..Scan::default()
        })
    });
    Inspection
}
pub(super) fn visit(id: TypeId, performed: u64) {
    SCAN.with(|state| {
        let mut scan = state.get();
        assert!(scan.active);
        scan.visits += 1;
        scan.since_poll += 1;
        scan.id_sum += u64::from(id.0);
        if scan.first.is_none() {
            scan.first = Some(id);
        }
        scan.last = Some(id);
        if performed <= scan.last_work {
            scan.uncharged += 1;
        }
        scan.last_work = performed;
        state.set(scan);
    });
}
// Only the actual test probe calls this. No observer creates a Work poll/unit.
pub(super) fn poll() -> Scan {
    SCAN.with(|state| {
        let mut scan = state.get();
        if scan.active {
            scan.polls += 1;
            scan.max_gap = scan.max_gap.max(scan.since_poll);
            scan.since_poll = 0;
            state.set(scan);
        }
        scan
    })
}
pub(super) fn snapshot() -> Scan {
    SCAN.with(Cell::get)
}
