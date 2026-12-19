//! Ordinary Rust emission pipeline: entry driver, declaration IR, construction
//! ABI, projection and builtin-sum carriers, and registered factory generation.
pub(super) mod driver;
pub(super) mod emission;
pub(super) mod emission_ir;
pub(super) mod construction;
pub(super) mod projection;
pub(super) mod builtin_sum;
pub(super) mod registered_factory;
