//! Additive C36 structural declarations. Bodies and live Source admission belong to P8.
mod model;
mod contract;
mod emit;
mod metadata;
mod output;
mod symbols;
mod search;
pub use emit::render_c_source_types;
pub use metadata::{c_source_key_inventory, c_source_module_api, read_c_source_module_candidate};
pub use model::*;
