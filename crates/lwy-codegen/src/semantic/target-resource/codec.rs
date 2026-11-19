//! Closed codec carrier: per-root source/schema projections, frozen shape and
//! helper-metadata projection laws, source helper contract joins, and the
//! original Codec source-to-public-runtime associations, grouped to keep
//! target-resource within its direct-file cap. Module names are re-exported by
//! the parent so the original `target_resource::<module>::` paths resolve.

pub(in crate::semantic::target_resource) mod codec_runtime;
pub(in crate::semantic::target_resource) mod codec_shape;
pub(in crate::semantic::target_resource) mod codecs;
pub(in crate::semantic::target_resource) mod helper_metadata;
pub(in crate::semantic::target_resource) mod helpers;
