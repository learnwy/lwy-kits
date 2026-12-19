//! Thin re-export shim for the canonical shared target-support fixtures.
//!
//! The `semantic_swift` and `semantic_target` integration suites previously held
//! byte-identical copies of this fixture family. The canonical implementation now
//! lives in `tests/semantic_support`; this shim preserves the historical
//! `support` module path and its `support::*` API for every call site.
#[path = "../../semantic_support/mod.rs"]
mod canonical;

pub use canonical::*;
