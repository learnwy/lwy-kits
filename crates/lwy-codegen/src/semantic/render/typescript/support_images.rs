//! Runtime images retain their admitted references and separate result-only views.
mod model;
mod plan;
pub(super) use model::*;
pub(super) use plan::plan;

mod aliases;
pub(super) use aliases::graph_alias;

#[cfg(test)]
mod tests;
