//! Concrete method-body emission for nominal shapes: callable ports, private
//! CoreItem storage, staging declarations and typed decision ports. Grouped to
//! keep the nominal folder within the source-file cap; members stay private to
//! the nominal module exactly as they were before the move.
pub(super) use super::*;

pub(super) mod body_callable;
pub(super) mod body_decision;
pub(super) mod body_staging;
pub(super) mod body_storage;
