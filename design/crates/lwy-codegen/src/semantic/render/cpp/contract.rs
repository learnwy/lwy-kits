//! Helper contracts and projections: helper metadata and its pre-request
//! copies, native call identity, the resource projection carrier, and the
//! source-owned value-root contract carrier with its spec. Grouped to keep the
//! `cpp` folder within the source-file cap; members stay private to the `cpp`
//! renderer exactly as they were before the move.
pub(in crate::semantic::render::cpp) mod helper_copy;
pub(in crate::semantic::render::cpp) mod helper_metadata;
pub(in crate::semantic::render::cpp) mod native_identity;
pub(in crate::semantic::render::cpp) mod projection;
pub(in crate::semantic::render::cpp) mod value_root;
