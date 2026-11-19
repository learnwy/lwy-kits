//! Closed codec source projection; schema data is never an executable interpreter.
mod descriptor;
mod scalar;
pub(in crate::semantic::render::typescript) use descriptor::{descriptor, identity};
pub(in crate::semantic::render::typescript) use scalar::{
    boolean_primitive_v2, primitive_for_run, primitive_worker, primitive_worker_v2,
};

#[cfg(test)]
mod tests;
