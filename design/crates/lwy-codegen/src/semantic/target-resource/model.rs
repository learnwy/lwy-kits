//! Versioned resource model carrier: complete closed records, the shape algebra,
//! borrowed shape substitution, the canonical byte-key index, validated canonical
//! keys and request-local structural equivalence, grouped to keep target-resource
//! within its direct-file cap. Module names are re-exported by the parent so the
//! original `target_resource::<module>::` paths resolve.

pub(in crate::semantic::target_resource) mod equivalence;
pub(in crate::semantic::target_resource) mod key_index;
pub(in crate::semantic::target_resource) mod model;
pub(in crate::semantic::target_resource) mod ordered_keys;
pub(in crate::semantic::target_resource) mod shape;
pub(in crate::semantic::target_resource) mod shape_map;

// The original `model` and `shape` modules now live at `model::model` and
// `model::shape`; re-export their full public surfaces at the carrier name so the
// parent's `pub use model::*` glob keeps the same fully-public visibility and the
// original `target_resource::<Item>` paths resolve unchanged.
pub use model::*;
pub use shape::*;
