//! The borrowed Graph/Library model and the nominal emission layer built on
//! it: value and array views, receiver-owned member API planning and finite
//! nominal registration. Grouped to keep the swift folder within the
//! source-file cap; visibility stays bounded to the swift render module.
pub(super) use super::*;

pub(super) mod array;
pub(super) mod member_api;
pub(super) mod nominal;
pub(super) mod value;
