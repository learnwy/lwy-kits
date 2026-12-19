//! The range-witness cluster: ordinary and nested range emission, the
//! operation family, protocol calls, admission, and the symbol/IR index that
//! records them. Grouped to keep the `emission` folder within the source-file
//! cap; members stay scoped to the emission module exactly as before.

pub(super) mod admission;
pub(super) mod family;
pub(super) mod index;
pub(super) mod ir;
pub(super) mod nested_range;
pub(super) mod protocols;
pub(super) mod range;
mod range_factory;
