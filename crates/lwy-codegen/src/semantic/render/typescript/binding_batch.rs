//! Ordinary binding emission and independently retained declaration facts.
mod error;
mod model;
mod emission;
pub(super) use emission::emit;
pub(super) use model::{BindingBatch, BindingBatchInput, BindingDeclarations};
#[cfg(test)]
mod tests;
