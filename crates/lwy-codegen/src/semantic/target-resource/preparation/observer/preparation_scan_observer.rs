//! Test-only real inspection observations, independent of Work's unit counter.
use crate::semantic::graph::TypeId;
use std::cell::Cell;
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::semantic::target_resource) struct Scan {
    pub(in crate::semantic::target_resource) active: bool,
    pub(in crate::semantic::target_resource) start: u64,
    pub(in crate::semantic::target_resource) last_work: u64,
    pub(in crate::semantic::target_resource) visits: usize,
    pub(in crate::semantic::target_resource) first: Option<TypeId>,
    pub(in crate::semantic::target_resource) last: Option<TypeId>,
    pub(in crate::semantic::target_resource) id_sum: u64,
    pub(in crate::semantic::target_resource) uncharged: usize,
    pub(in crate::semantic::target_resource) polls: usize,
    pub(in crate::semantic::target_resource) since_poll: usize,
    pub(in crate::semantic::target_resource) max_gap: usize,
}
thread_local! { static SCAN: Cell<Scan> = Cell::new(Scan::default()); }
pub(in crate::semantic::target_resource) struct Inspection;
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
pub(in crate::semantic::target_resource) fn begin(performed: u64) -> Inspection {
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
pub(in crate::semantic::target_resource) fn visit(id: TypeId, performed: u64) {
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
pub(in crate::semantic::target_resource) fn poll() -> Scan {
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
pub(in crate::semantic::target_resource) fn snapshot() -> Scan {
    SCAN.with(Cell::get)
}
