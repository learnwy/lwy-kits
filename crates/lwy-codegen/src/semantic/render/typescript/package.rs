//! Actual package/type/operation/factory assembly for TypeScript executable routes.
mod assembly;
mod core;
mod factory;
mod library;
mod operation_api;
#[cfg(test)]
mod ordinary_routes;
mod type_declarations;

pub(super) use assembly::aggregate::{generated, generated_v2};
pub(super) use core::model;
#[cfg(test)]
pub(super) use ordinary_routes::ordinary_package::{bound, source};
