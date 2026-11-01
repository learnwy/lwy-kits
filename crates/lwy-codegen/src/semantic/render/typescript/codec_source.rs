//! Closed codec source projection; schema data is never an executable interpreter.
mod descriptor;
mod scalar;
pub(super) use descriptor::{descriptor, identity};
pub(super) use scalar::{primitive, primitive_worker};

#[cfg(test)]
mod tests;
