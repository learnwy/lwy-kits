//! Shared validation core: typed failures, bounded value checks and per-domain validators.
mod context;
mod declarations;
mod entry;
mod error;
mod exports;
mod helpers;
mod origins;
pub(in crate::semantic::validate) mod values;

pub use context::*;
pub(crate) use entry::{
    Budget, valid_artifact_path, valid_conversion_symbol, valid_ident, validate_with_context,
};
pub use entry::{ValidatedRequest, validate_request};
pub use error::*;
