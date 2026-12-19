//! Operation ABI selection, visibility, planned API metadata, and ordinary declarations.
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod operation_declarations;
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod operation_modules;
pub(in crate::semantic::render::typescript::package) mod operations;
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod planned_api;
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod reference_names;
pub(in crate::semantic::render::typescript::package) mod visibility;
