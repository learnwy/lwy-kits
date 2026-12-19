//! Finite schema-specific codec plans, independent of concrete emitters.
mod schema;
mod plan;
mod types;
pub(crate) use plan::plan;
pub use schema::*;
pub use types::*;
