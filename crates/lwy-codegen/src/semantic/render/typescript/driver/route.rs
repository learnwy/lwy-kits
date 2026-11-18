//! Public TypeScript render routes share one source-control policy.
pub(in crate::semantic::render::typescript::driver) mod generated;
pub(in crate::semantic::render::typescript::driver) mod policy;
#[cfg(test)]
pub(in crate::semantic::render::typescript::driver) mod bound;
#[cfg(test)]
pub(in crate::semantic::render::typescript::driver) mod source;
