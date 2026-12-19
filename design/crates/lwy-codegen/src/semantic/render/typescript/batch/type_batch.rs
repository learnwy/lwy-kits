//! Type declarations and provenance share actual emitted spans.
mod emission;
mod model;
pub(in crate::semantic::render::typescript) use emission::emit;
pub(in crate::semantic::render::typescript) use model::*;
#[cfg(test)]
mod tests;
