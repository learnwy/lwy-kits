//! Ordinary Rust 2024 emission through the original public APP owners.
mod driver;
mod emission_ir;
mod construction;
mod admission;
mod package;
mod names;
mod text;
mod representation;
mod projection;
mod builtin_sum;
mod nominal;
mod registered_factory;
mod emission;
mod origins;

pub use driver::{render_rust_emission_with_work_v1, render_rust_v1};
pub use emission_ir::{
    RustContextV1, RustOperationViewV1, RustOrdinaryRegistrationViewV1,
    RustOrdinaryTypeWitnessViewV1, RustResultV1, RustSourceSetupV1, RustTargetEmissionV1,
};

pub use construction::{RustConstructionStageV1, RustConstructionV1};
