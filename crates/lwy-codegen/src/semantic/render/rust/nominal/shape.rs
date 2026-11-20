//! The nominal-type definition cluster: identity, schema, callables, scalars,
//! composites, and the source definitions that feed them. Grouped to keep the
//! `nominal` folder within the source-file cap; members stay private to the
//! nominal module exactly as they were before the move.

mod callable;
mod composites;
pub(in crate::semantic::render::rust) mod definitions;
mod identity;
mod scalars;
pub(in crate::semantic::render::rust) mod schema;

pub(in crate::semantic::render::rust) use definitions::source as definitions;
