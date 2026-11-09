//! Actual package/type/operation/factory assembly for TypeScript executable routes.
mod aggregate;
mod body;
mod aliases;
mod associations;
#[cfg(test)]
mod binding_modules;
#[cfg(test)]
mod bindings;
mod canonical;
mod codec_programs;
mod codec_support;
mod codec_resource;
mod collect;
mod factories;
mod factory_entries;
mod factory_modules;
mod fragments;
mod imports;
mod index;
mod json;
pub(super) mod model;
#[cfg(test)]
mod module_imports;
mod names;
#[cfg(test)]
mod operation_declarations;
#[cfg(test)]
mod operation_modules;
mod operations;
#[cfg(test)]
mod ordinary;
#[cfg(test)]
mod ordinary_package;
mod output;
mod placements;
#[cfg(test)]
mod planned_api;
mod prepare;
#[cfg(test)]
mod reference_names;
mod requirements;
mod support;
#[cfg(test)]
mod support_modules;
mod support_nominal;
#[cfg(test)]
mod type_modules;
mod visibility;
pub(super) use aggregate::{generated, generated_v2};
#[cfg(test)]
pub(super) use ordinary_package::{bound, source};
