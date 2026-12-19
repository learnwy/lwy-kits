//! Swift 6 semantic emission through selected public LwyAppCore contracts.
//!
//! The renderer is split into cohesive sub-facades to stay within the source-file cap. Each
//! sub-facade owns a cluster; the leaf modules are re-exported here at `pub(super)` visibility so
//! cross-cluster `super::<leaf>::` paths inside the renderer keep resolving exactly as before.

mod codec;
mod foundation;
mod model;
mod pipeline;
mod registered_factory;
mod representation;
mod support;

pub(in crate::semantic::render::swift) use foundation::{
    names, package, rejection, scalar, source_marks, text,
};
pub(in crate::semantic::render::swift) use model::{array, member_api, nominal, value};

pub use pipeline::driver::*;

#[cfg(test)]
mod tests;
