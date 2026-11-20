//! The borrowed Graph/Library model and the nominal emission layer built on
//! it: value and array views, receiver-owned member API planning and finite
//! nominal registration. Grouped to keep the swift folder within the
//! source-file cap; visibility stays bounded to the swift render module.
pub(super) use super::*;

pub(in crate::semantic::render::swift) mod array;
pub(in crate::semantic::render::swift) mod member_api;
pub(in crate::semantic::render::swift) mod nominal;
pub(in crate::semantic::render::swift) mod value;
