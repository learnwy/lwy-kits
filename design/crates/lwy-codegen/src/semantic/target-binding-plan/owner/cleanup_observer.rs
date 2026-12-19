//! Binding-specific adoption/disposal observations using the sole shared allocator.
use crate::semantic::request::{DeclArgument, DeclSignature, DeclType};
use crate::semantic::target_resource::wire::closed_wire::Wire;
use std::cell::Cell;
thread_local! {
    static ADOPTIONS: Cell<usize> = const { Cell::new(0) };
    static DISPOSALS: Cell<usize> = const { Cell::new(0) };
    static WIDEST_DISPOSED: Cell<usize> = const { Cell::new(0) };
    static WIDEST_ADOPTED: Cell<usize> = const { Cell::new(0) };
}
pub(super) struct Observation {
    _allocation: crate::semantic::cleanup_observer::Observation,
}
fn width(value: &DeclType) -> usize {
    match value {
        DeclType::Named { args, .. } => args
            .iter()
            .filter_map(|arg| match arg {
                DeclArgument::Type(DeclType::Tuple(values)) => Some(values.len()),
                _ => None,
            })
            .max()
            .unwrap_or(0),
        _ => 0,
    }
}
pub(super) fn begin(value: &impl Wire) -> Observation {
    DISPOSALS.with(|count| count.set(count.get() + 1));
    if let Some(signature) = value.as_any().downcast_ref::<DeclSignature>() {
        let mut widest = width(&signature.returns);
        for parameter in &signature.parameters {
            widest = widest.max(width(&parameter.ty));
            if let DeclType::Tuple(values) = &parameter.ty {
                for value in values {
                    widest = widest.max(width(value));
                }
            }
        }
        WIDEST_DISPOSED.with(|prior| prior.set(prior.get().max(widest)));
    }
    Observation {
        _allocation: crate::semantic::cleanup_observer::begin(),
    }
}
pub(crate) fn reset() {
    crate::semantic::cleanup_observer::reset();
    ADOPTIONS.with(|value| value.set(0));
    WIDEST_ADOPTED.with(|value| value.set(0));
    DISPOSALS.with(|value| value.set(0));
    WIDEST_DISPOSED.with(|value| value.set(0));
}
pub(crate) fn adopted(value: &DeclType) {
    ADOPTIONS.with(|count| count.set(count.get() + 1));
    // Observe the actual adopted fixture frontier, not a predicted sizing formula.
    let width = width(value);
    WIDEST_ADOPTED.with(|widest| widest.set(widest.get().max(width)));
}
pub(crate) fn adoptions() -> usize {
    ADOPTIONS.with(Cell::get)
}
pub(crate) fn widest() -> usize {
    WIDEST_ADOPTED.with(Cell::get)
}
pub(crate) fn allocation_counts() -> (usize, usize) {
    crate::semantic::cleanup_observer::allocation_counts()
}
pub(crate) fn disposal_counts() -> (usize, usize) {
    (DISPOSALS.with(Cell::get), WIDEST_DISPOSED.with(Cell::get))
}
