//! Fixed public native ports derive signatures from original admitted selections.
mod model;
mod references;
mod shapes;
mod plan;
pub(super) use model::*;
pub(super) use plan::derive;
pub(super) use shapes::rejected;

pub(super) use references::same as same_reference;

mod representations;
pub(super) use representations::check as check_representations;

mod contract;
mod hash;
// Keep Hash's admitted typed IR separate from the host-leaf factory selector.
// Its executable integration needs the real private registration/engine owner.
pub(super) use hash::derive as derive_hash;
