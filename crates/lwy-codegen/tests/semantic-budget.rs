mod support;
use lwy_codegen::semantic::{graph::*, validate::*};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use support::*;

struct MeasuredAllocator;
thread_local! {
    static MEASURING: Cell<bool> = const { Cell::new(false) };
    static LARGEST: Cell<usize> = const { Cell::new(0) };
}
fn record(size: usize) {
    if MEASURING.try_with(Cell::get).unwrap_or(false) {
        let _ = LARGEST.try_with(|largest| largest.set(largest.get().max(size)));
    }
}
unsafe impl GlobalAlloc for MeasuredAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        unsafe { System.realloc(pointer, layout, new_size) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: MeasuredAllocator = MeasuredAllocator;
struct Measurement;
impl Measurement {
    fn start() -> Self {
        LARGEST.with(|largest| largest.set(0));
        MEASURING.with(|active| active.set(true));
        Self
    }
}
impl Drop for Measurement {
    fn drop(&mut self) {
        MEASURING.with(|active| active.set(false));
    }
}

#[test]
fn unadmitted_wide_edges_are_not_copied_before_limit_rejection() {
    let edge_count = 100_000;
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Bool)),
            node(2, TypeShape::Tuple(vec![TypeId(1); edge_count])),
        ],
        2,
    );
    r.limits.steps = 5;
    let measurement = Measurement::start();
    let result = validate_request(&r);
    let largest = LARGEST.with(Cell::get);
    drop(measurement);
    let error = result.unwrap_err();
    assert_eq!(error.code, RenderRejectCode::Limit);
    assert_eq!(error.issue, ValidationIssue::Steps);
    assert!(
        largest < edge_count * size_of::<TypeId>(),
        "validator materialized unadmitted wide edges: largest allocation {largest}"
    );

    // The same graph is valid with sufficient admission; width is not a second quota.
    r.limits.steps = u64::MAX;
    let admitted = validate_request(&r).unwrap();
    assert_eq!(
        admitted.node(TypeId(2)).unwrap().shape,
        r.graph.nodes[1].shape
    );
}
