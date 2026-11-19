//! Test-only milestones at the actual prepared-view reserve and adoption boundaries.
use std::cell::Cell;
thread_local! {
    static ATTEMPT: Cell<Option<(u64, usize)>> = const { Cell::new(None) };
    static RESERVED: Cell<usize> = const { Cell::new(0) };
    static ADOPTED: Cell<usize> = const { Cell::new(0) };
}
pub(in crate::semantic::target_resource) fn reset() {
    ATTEMPT.with(|value| value.set(None));
    RESERVED.with(|value| value.set(0));
    ADOPTED.with(|value| value.set(0));
}
pub(in crate::semantic::target_resource) fn attempting(performed: u64, capacity: usize) {
    ATTEMPT.with(|value| value.set(Some((performed, capacity))));
}
pub(in crate::semantic::target_resource) fn reserved() {
    RESERVED.with(|value| value.set(value.get() + 1));
}
pub(in crate::semantic::target_resource) fn adopted() {
    ADOPTED.with(|value| value.set(value.get() + 1));
}
pub(in crate::semantic::target_resource) fn counts() -> (Option<(u64, usize)>, usize, usize) {
    (
        ATTEMPT.with(Cell::get),
        RESERVED.with(Cell::get),
        ADOPTED.with(Cell::get),
    )
}
