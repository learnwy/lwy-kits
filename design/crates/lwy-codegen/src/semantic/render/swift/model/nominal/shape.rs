//! Structural shape emission for nominal types: product and sequence
//! declarations, the consumer-owned type conversions and public member
//! operations. Grouped to keep the nominal folder within the source-file cap;
//! members stay private to the nominal module exactly as they were before the
//! move.
pub(super) use super::*;

pub(super) mod conversion;
pub(super) mod operations;
pub(super) mod product;
pub(super) mod sequence;
