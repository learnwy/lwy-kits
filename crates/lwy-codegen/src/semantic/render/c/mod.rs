//! Hosted C17 structural emission through public, caller-selected helper contracts.
#[cfg(feature = "semantic-c-source")]
pub mod source;
mod artifact;
mod api;
mod abi;
mod accessor;
pub use api::*;
mod context;
mod coverage;
mod declaration;
mod emit;
mod layout;
mod names;
mod output;
mod scalar;
mod case;
mod projection;
mod range;
pub use context::*;
pub use emit::{render_c, render_c_with_context};
