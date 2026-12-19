//! Graph type, transparent alias, and generated nominal-class declaration emission.
pub(in crate::semantic::render::typescript::package) mod aliases;
pub(in crate::semantic::render::typescript::package) mod canonical;
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod type_modules;
// `types.rs` is a pre-existing undeclared carrier (not part of the build) and
// stays undeclared after the move; remove this note if it is ever wired in.
