//! Ordinary binding emission and independently retained declaration facts.
mod error;
mod model;
mod emission;
pub(in crate::semantic::render::typescript) use emission::emit;
pub(in crate::semantic::render::typescript) use model::{
    BindingBatch, BindingBatchInput, BindingDeclarations,
};
#[cfg(test)]
mod tests;
