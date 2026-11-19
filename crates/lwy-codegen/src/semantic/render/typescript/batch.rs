//! TypeScript batch codec/source emission and native members, grouped to reduce
//! the folder's direct file count while keeping `typescript::<module>::` paths
//! resolvable.

pub(in crate::semantic::render::typescript) mod codecs;
pub(in crate::semantic::render::typescript) mod codec_source;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod binding_batch;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod type_batch;
pub(in crate::semantic::render::typescript) mod native_members;
pub(in crate::semantic::render::typescript) mod operation_obligations;
