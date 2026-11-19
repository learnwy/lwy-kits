//! TypeScript supporting modules: output artifacts and ownership, lexical
//! names, operation planning, builtin sums, and test support, grouped to reduce
//! the folder's direct file count while keeping `typescript::<module>::` paths
//! resolvable.

pub(in crate::semantic::render::typescript) mod artifacts;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod finalization;
pub(in crate::semantic::render::typescript) mod names;
pub(in crate::semantic::render::typescript) mod output_owner;
pub(in crate::semantic::render::typescript) mod operation_plan;
pub(in crate::semantic::render::typescript) mod builtin_sums;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod test_support;
pub(in crate::semantic::render::typescript) mod work;
