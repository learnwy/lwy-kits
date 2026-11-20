//! The Swift render pipeline: public driver routes, completion assembly,
//! admission validation and ordinary source emission. Grouped to keep the
//! swift folder within the source-file cap; visibility stays bounded to the
//! swift render module.
pub(super) use super::*;

pub(in crate::semantic::render::swift) mod admission;
pub(in crate::semantic::render::swift) mod completion;
pub(in crate::semantic::render::swift) mod driver;
pub(in crate::semantic::render::swift) mod emission;
