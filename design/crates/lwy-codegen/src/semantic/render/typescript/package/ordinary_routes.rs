//! Test-gated ordinary source/bound routes: staging, binding modules, and package entry points.
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod binding_modules;
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod bindings;
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod ordinary;
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) mod ordinary_package;
