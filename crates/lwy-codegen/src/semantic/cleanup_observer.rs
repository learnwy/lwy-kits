//! Sole unit-test allocator observer, below resource and binding test support.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
struct Allocator;
thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static REALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}
fn record(reallocation: bool) {
    if ACTIVE.try_with(Cell::get).unwrap_or(false) {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        if reallocation {
            let _ = REALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
    }
}
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(false);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(false);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(true);
        unsafe { System.realloc(pointer, layout, new_size) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: Allocator = Allocator;
pub(super) struct Observation(bool);
impl Drop for Observation {
    fn drop(&mut self) {
        ACTIVE.with(|active| active.set(self.0));
    }
}
pub(super) fn begin() -> Observation {
    Observation(ACTIVE.with(|active| active.replace(true)))
}
pub(super) fn reset() {
    ALLOCATIONS.with(|value| value.set(0));
    REALLOCATIONS.with(|value| value.set(0));
}
pub(super) fn allocation_counts() -> (usize, usize) {
    (ALLOCATIONS.with(Cell::get), REALLOCATIONS.with(Cell::get))
}
