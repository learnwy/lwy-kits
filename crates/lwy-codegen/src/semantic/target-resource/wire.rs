//! Closed wire carrier: the DTO codec trait and macros, typed reader/writer
//! codec stack, canonical byte comparison and typed materialization, grouped to
//! keep target-resource within its direct-file cap. Module names are re-exported
//! by the parent so the original `target_resource::<module>::` paths resolve.

pub(in crate::semantic::target_resource) mod wire;
pub(in crate::semantic::target_resource) mod wire_materialize;
pub(in crate::semantic::target_resource) mod wire_compare;
pub(in crate::semantic::target_resource) mod wire_record_sequence;
pub(in crate::semantic) mod closed_wire;
pub(in crate::semantic::target_resource) mod wire_sequence;
pub(in crate::semantic::target_resource) mod codec;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod tests;

// The original `wire` module now lives at `wire::wire`; re-export its surface at
// the carrier name so `super::wire::{Wire, Cleanup, ...}` paths stay resolvable.
pub(in crate::semantic::target_resource) use wire::*;
