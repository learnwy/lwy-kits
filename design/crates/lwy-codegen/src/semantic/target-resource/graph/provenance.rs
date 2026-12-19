//! Provenance subcarrier: identity values and provenance DAG checks, the origin
//! entry table, artifact integrity/span laws, and the live source bundle, grouped
//! to keep the graph carrier within its direct-file cap. Module names are
//! re-exported by the parent facades so the original
//! `target_resource::<module>::` paths resolve.

pub(in crate::semantic::target_resource) mod artifact_source;
pub(in crate::semantic::target_resource) mod artifacts;
pub(in crate::semantic::target_resource) mod provenance;
pub(in crate::semantic::target_resource) mod provenance_table;
