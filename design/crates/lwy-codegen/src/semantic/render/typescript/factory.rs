//! TypeScript factory/family source generation, grouped to reduce the folder's
//! direct file count while keeping `typescript::<module>::` paths resolvable.

pub(in crate::semantic::render::typescript) mod attempt;
pub(in crate::semantic::render::typescript) mod factory_source;
pub(in crate::semantic::render::typescript) mod family_source;
pub(in crate::semantic::render::typescript) mod factory_names;
pub(in crate::semantic::render::typescript) mod generated_completion;
pub(in crate::semantic::render::typescript) mod generated_completion_v2;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod completion;
pub(in crate::semantic::render::typescript) mod signature_plan;
