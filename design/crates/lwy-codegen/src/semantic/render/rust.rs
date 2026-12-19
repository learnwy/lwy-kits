//! Ordinary Rust 2024 emission through the original public APP owners.
//!
//! The emission pipeline (driver, IR, construction, projection, builtin sums, registered
//! factory) is grouped under the `emission` sub-facade to stay within the source-file cap; the
//! remaining leaf modules stay at the renderer root. The public item surface is preserved by
//! re-exporting through the new `emission::` paths.

mod admission;
mod emission;
mod names;
mod nominal;
mod origins;
mod package;
mod representation;
mod text;

pub use emission::driver::{render_rust_emission_with_work_v1, render_rust_v1};
pub use emission::emission_ir::{
    RustContextV1, RustOperationViewV1, RustOrdinaryRegistrationViewV1,
    RustOrdinaryTypeWitnessViewV1, RustResultV1, RustSourceSetupV1, RustTargetEmissionV1,
};

pub use emission::construction::{RustConstructionStageV1, RustConstructionV1};
