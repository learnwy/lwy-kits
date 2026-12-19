//! Structural planning for the C17 renderer: ordinary schema layouts, required
//! coverage, handle declarations, range markers, structural projection, and
//! generated-artifact assembly. Grouped to keep the `c` folder within the
//! source-file cap; members stay visible to the `c` renderer exactly as before.
pub(in crate::semantic::render::c) mod artifact;
pub(in crate::semantic::render::c) mod coverage;
pub(in crate::semantic::render::c) mod declaration;
pub(in crate::semantic::render::c) mod layout;
pub(in crate::semantic::render::c) mod projection;
pub(in crate::semantic::render::c) mod range;
