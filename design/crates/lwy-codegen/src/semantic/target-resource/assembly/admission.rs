//! Admission subcarrier: the single real reader/encoder pipeline, source-neutral
//! kernels, the request/control Work owner, the fresh-reader resolver, request
//! identity and the Range companion. Module names are re-exported by the parent so
//! the original `target_resource::<module>::` paths resolve.

pub(in crate::semantic::target_resource) mod admit;
pub(in crate::semantic::target_resource) mod binding;
pub(in crate::semantic::target_resource) mod companion;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod companion_polling_tests;
pub(in crate::semantic::target_resource) mod request_identity;
pub(in crate::semantic::target_resource) mod resolver;
pub(in crate::semantic::target_resource) mod source;
pub(in crate::semantic::target_resource) mod work;
