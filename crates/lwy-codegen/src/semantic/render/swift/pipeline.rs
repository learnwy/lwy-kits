//! The Swift render pipeline: public driver routes, completion assembly,
//! admission validation and ordinary source emission. Grouped to keep the
//! swift folder within the source-file cap; visibility stays bounded to the
//! swift render module.
pub(super) use super::*;

pub(super) mod admission;
pub(super) mod completion;
pub(super) mod driver;
pub(super) mod emission;
