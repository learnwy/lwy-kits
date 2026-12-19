//! Hosted C17 structural emission through public, caller-selected helper contracts.
mod abi;
mod api;
mod context;
mod emission;
mod names;
mod output;
mod structure;

pub use api::*;
pub use context::*;
pub use emission::{render_c, render_c_with_context};
