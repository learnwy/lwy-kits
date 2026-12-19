//! Graph carrier: controlled node/topology checks, symbol and declaration
//! closure, local-binder validation, finite definition closure, range bindings
//! and the provenance DAG/sub-source group, grouped to keep target-resource
//! within its direct-file cap. Module names are re-exported by the parent so the
//! original `target_resource::<module>::` paths resolve.

pub(in crate::semantic::target_resource) mod checked_graph;
pub(in crate::semantic::target_resource) mod declaration_expressions;
pub(in crate::semantic::target_resource) mod declarations;
pub(in crate::semantic::target_resource) mod definitions;
pub(in crate::semantic::target_resource) mod graph;
pub(in crate::semantic::target_resource) mod joins;
pub(in crate::semantic::target_resource) mod provenance;
pub(in crate::semantic::target_resource) mod ranges;

// The original `graph` module now lives at `graph::graph`; re-export its surface at
// the carrier name so `super::graph::{references, validate, ...}` paths stay resolvable.
pub(in crate::semantic::target_resource) use graph::*;
