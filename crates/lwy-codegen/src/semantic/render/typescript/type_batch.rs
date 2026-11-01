//! Type declarations and provenance share actual emitted spans.
mod emission;
mod model;
pub(super) use emission::emit;
pub(super) use model::*;
#[cfg(test)]
mod tests;
